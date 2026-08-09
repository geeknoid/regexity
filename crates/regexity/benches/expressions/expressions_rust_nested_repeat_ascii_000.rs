//! Count workloads for related rust expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_rust_nested_repeat_ascii_000";
regexity::regex!(
    Native0,
    "urn:uuid:([0-9a-fA-F]{8}(?:-[0-9a-fA-F]{4}){3}-[0-9a-fA-F]{12})",
    dialect = Rust
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Native1,
    "\\{(#[a-z0-9]+(?:[-_][a-z0-9]+)*)\\}",
    dialect = Rust
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Native2, "xox[baprs]-([0-9a-zA-Z]{10,48})?", dialect = Rust);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Native3, "S-1-[0-9]+(?:-[0-9]+)+", dialect = Rust);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Native4,
    "-----BEGIN RSA PRIVATE KEY-----(?:\\r?\\n[!-~ \\t]*)*?\\r?\\n-----END RSA PRIVATE KEY-----",
    dialect = Rust
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Native5,
    "-----BEGIN EC PRIVATE KEY-----(?:\\r?\\n[!-~ \\t]*)*?\\r?\\n-----END EC PRIVATE KEY-----",
    dialect = Rust
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Native6,
    "-----BEGIN DSA PRIVATE KEY-----(?:\\r?\\n[!-~ \\t]*)*?\\r?\\n-----END DSA PRIVATE KEY-----",
    dialect = Rust
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Native7,
    "-----BEGIN PRIVATE KEY-----(?:\\r?\\n[!-~ \\t]*)*?\\r?\\n-----END PRIVATE KEY-----",
    dialect = Rust
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Native8,
    "-----BEGIN OPENSSH PRIVATE KEY-----(?:\\r?\\n[!-~ \\t]*)*?\\r?\\n-----END OPENSSH PRIVATE KEY-----",
    dialect = Rust
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Native9,
    "-----BEGIN ENCRYPTED PRIVATE KEY-----(?:\\r?\\n[!-~ \\t]*)*?\\r?\\n-----END ENCRYPTED PRIVATE KEY-----",
    dialect = Rust
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Native10,
    "\\$\\$ LANGUAGE plpgsql(?:[ \\t\\r\\n]+SECURITY[ \\t\\r\\n]+DEFINER)?;",
    dialect = Rust
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
static ENTRIES: [support::Entry; 11usize] = [
    support::Entry {
        local: 0usize,
        index: 14658usize,
        id: "9352f6b751c17362",
        pattern: "urn:uuid:([0-9a-fA-F]{8}(?:-[0-9a-fA-F]{4}){3}-[0-9a-fA-F]{12})",
        engine: "Rust regex",
        url: "https://github.com/PostPerfection/dcpdoctor/blob/175b71cc99861b9da45b38454734f4316d66a93e/rust/crates/dcpdoctor-core/src/validators.rs#L114",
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
        index: 14808usize,
        id: "f8121170dcf58c71",
        pattern: "\\{(#[a-z0-9]+(?:[-_][a-z0-9]+)*)\\}",
        engine: "Rust regex",
        url: "https://github.com/yceffort/rust-markdownlint/blob/94823412f7376466e46bf6a6ecc4ec275c5895ab/crates/core/src/rules/md051.rs#L25",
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
        index: 13926usize,
        id: "b3d9e7f586b0f9e8",
        pattern: "xox[baprs]-([0-9a-zA-Z]{10,48})?",
        engine: "Rust regex",
        url: "https://github.com/biomejs/biome/blob/e2fc03669886732ac9c768aa00f3ffae46241848/crates/biome_js_analyze/src/lint/security/no_secrets.rs#L203",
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
        index: 14688usize,
        id: "0d15a66820c724f3",
        pattern: "S-1-[0-9]+(?:-[0-9]+)+",
        engine: "Rust regex",
        url: "https://github.com/limecloud/lime/blob/6f03e3a1a30890164d8f39062a9915384c0401d6/lime-rs/crates/tool-runtime/tests/windows_restricted_execution.rs#L141",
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
        index: 14476usize,
        id: "1730b83af38e44d8",
        pattern: "-----BEGIN RSA PRIVATE KEY-----(?:\\r?\\n[!-~ \\t]*)*?\\r?\\n-----END RSA PRIVATE KEY-----",
        engine: "Rust regex",
        url: "https://github.com/microsoft/agent-governance-toolkit/blob/46463ef8689433817fcc0c582a7881f515d4df15/agent-governance-rust/agentmesh-mcp/src/mcp/redactor.rs#L110",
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
        index: 14477usize,
        id: "5c3189a7b1515358",
        pattern: "-----BEGIN EC PRIVATE KEY-----(?:\\r?\\n[!-~ \\t]*)*?\\r?\\n-----END EC PRIVATE KEY-----",
        engine: "Rust regex",
        url: "https://github.com/microsoft/agent-governance-toolkit/blob/46463ef8689433817fcc0c582a7881f515d4df15/agent-governance-rust/agentmesh-mcp/src/mcp/redactor.rs#L117",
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
        index: 14478usize,
        id: "60465785af065c98",
        pattern: "-----BEGIN DSA PRIVATE KEY-----(?:\\r?\\n[!-~ \\t]*)*?\\r?\\n-----END DSA PRIVATE KEY-----",
        engine: "Rust regex",
        url: "https://github.com/microsoft/agent-governance-toolkit/blob/46463ef8689433817fcc0c582a7881f515d4df15/agent-governance-rust/agentmesh-mcp/src/mcp/redactor.rs#L124",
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
        index: 14481usize,
        id: "84830068e7cc6e88",
        pattern: "-----BEGIN PRIVATE KEY-----(?:\\r?\\n[!-~ \\t]*)*?\\r?\\n-----END PRIVATE KEY-----",
        engine: "Rust regex",
        url: "https://github.com/microsoft/agent-governance-toolkit/blob/46463ef8689433817fcc0c582a7881f515d4df15/agent-governance-rust/agentmesh-mcp/src/mcp/redactor.rs#L145",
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
        index: 14479usize,
        id: "b23e477d9d01d548",
        pattern: "-----BEGIN OPENSSH PRIVATE KEY-----(?:\\r?\\n[!-~ \\t]*)*?\\r?\\n-----END OPENSSH PRIVATE KEY-----",
        engine: "Rust regex",
        url: "https://github.com/microsoft/agent-governance-toolkit/blob/46463ef8689433817fcc0c582a7881f515d4df15/agent-governance-rust/agentmesh-mcp/src/mcp/redactor.rs#L131",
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
        index: 14480usize,
        id: "ce39c2aed346ff58",
        pattern: "-----BEGIN ENCRYPTED PRIVATE KEY-----(?:\\r?\\n[!-~ \\t]*)*?\\r?\\n-----END ENCRYPTED PRIVATE KEY-----",
        engine: "Rust regex",
        url: "https://github.com/microsoft/agent-governance-toolkit/blob/46463ef8689433817fcc0c582a7881f515d4df15/agent-governance-rust/agentmesh-mcp/src/mcp/redactor.rs#L138",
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
        index: 14863usize,
        id: "cad5b871bb15a6f5",
        pattern: "\\$\\$ LANGUAGE plpgsql(?:[ \\t\\r\\n]+SECURITY[ \\t\\r\\n]+DEFINER)?;",
        engine: "Rust regex",
        url: "https://github.com/Fabio29T/Nautilus-Trader/blob/153b30ad9c6310f31ce75fb9e3e722ad99ddcfb0/crates/infrastructure/src/sql/pg.rs#L258",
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
];
mod measurements {
    use super::*;
    fn setup_native_9352f6b751c17362(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9352F6B751C17362,
        GROUP_NAME,
        "count_rust_urn_uuid_0_9a_9352f6b751c17362"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9352f6b751c17362)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9352f6b751c17362)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9352f6b751c17362)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9352f6b751c17362)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9352f6b751c17362)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9352f6b751c17362)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9352f6b751c17362)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9352f6b751c17362)]
    #[bench::space_run(args = (8usize), setup = setup_native_9352f6b751c17362)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9352f6b751c17362)]
    #[bench::alternating(args = (10usize), setup = setup_native_9352f6b751c17362)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9352f6b751c17362)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9352f6b751c17362)]
    fn native_9352f6b751c17362(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9352f6b751c17362"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9352f6b751c17362(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9352F6B751C17362,
        GROUP_NAME,
        "count_rust_urn_uuid_0_9a_9352f6b751c17362"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9352f6b751c17362)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9352f6b751c17362)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9352f6b751c17362)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9352f6b751c17362)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9352f6b751c17362)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9352f6b751c17362)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9352f6b751c17362)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9352f6b751c17362)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9352f6b751c17362)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9352f6b751c17362)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9352f6b751c17362)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9352f6b751c17362)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9352f6b751c17362)]
    fn reference_9352f6b751c17362(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9352f6b751c17362"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f8121170dcf58c71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F8121170DCF58C71,
        GROUP_NAME,
        "count_rust_a_z0_9_a_f8121170dcf58c71"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f8121170dcf58c71)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f8121170dcf58c71)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f8121170dcf58c71)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f8121170dcf58c71)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f8121170dcf58c71)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f8121170dcf58c71)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f8121170dcf58c71)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f8121170dcf58c71)]
    #[bench::space_run(args = (8usize), setup = setup_native_f8121170dcf58c71)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f8121170dcf58c71)]
    #[bench::alternating(args = (10usize), setup = setup_native_f8121170dcf58c71)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f8121170dcf58c71)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f8121170dcf58c71)]
    fn native_f8121170dcf58c71(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f8121170dcf58c71"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f8121170dcf58c71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F8121170DCF58C71,
        GROUP_NAME,
        "count_rust_a_z0_9_a_f8121170dcf58c71"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f8121170dcf58c71)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f8121170dcf58c71)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f8121170dcf58c71)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f8121170dcf58c71)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f8121170dcf58c71)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f8121170dcf58c71)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f8121170dcf58c71)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f8121170dcf58c71)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f8121170dcf58c71)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f8121170dcf58c71)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f8121170dcf58c71)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f8121170dcf58c71)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f8121170dcf58c71)]
    fn reference_f8121170dcf58c71(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f8121170dcf58c71"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b3d9e7f586b0f9e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B3D9E7F586B0F9E8,
        GROUP_NAME,
        "count_rust_xox_baprs_0_9a_b3d9e7f586b0f9e8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b3d9e7f586b0f9e8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b3d9e7f586b0f9e8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b3d9e7f586b0f9e8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b3d9e7f586b0f9e8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b3d9e7f586b0f9e8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b3d9e7f586b0f9e8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b3d9e7f586b0f9e8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b3d9e7f586b0f9e8)]
    #[bench::space_run(args = (8usize), setup = setup_native_b3d9e7f586b0f9e8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b3d9e7f586b0f9e8)]
    #[bench::alternating(args = (10usize), setup = setup_native_b3d9e7f586b0f9e8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b3d9e7f586b0f9e8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b3d9e7f586b0f9e8)]
    fn native_b3d9e7f586b0f9e8(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b3d9e7f586b0f9e8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b3d9e7f586b0f9e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B3D9E7F586B0F9E8,
        GROUP_NAME,
        "count_rust_xox_baprs_0_9a_b3d9e7f586b0f9e8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b3d9e7f586b0f9e8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b3d9e7f586b0f9e8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b3d9e7f586b0f9e8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b3d9e7f586b0f9e8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b3d9e7f586b0f9e8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b3d9e7f586b0f9e8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b3d9e7f586b0f9e8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b3d9e7f586b0f9e8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b3d9e7f586b0f9e8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b3d9e7f586b0f9e8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b3d9e7f586b0f9e8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b3d9e7f586b0f9e8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b3d9e7f586b0f9e8)]
    fn reference_b3d9e7f586b0f9e8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b3d9e7f586b0f9e8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0d15a66820c724f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0D15A66820C724F3,
        GROUP_NAME,
        "count_rust_s_1_0_9_0d15a66820c724f3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0d15a66820c724f3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0d15a66820c724f3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0d15a66820c724f3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0d15a66820c724f3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0d15a66820c724f3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0d15a66820c724f3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0d15a66820c724f3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0d15a66820c724f3)]
    #[bench::space_run(args = (8usize), setup = setup_native_0d15a66820c724f3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0d15a66820c724f3)]
    #[bench::alternating(args = (10usize), setup = setup_native_0d15a66820c724f3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0d15a66820c724f3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0d15a66820c724f3)]
    fn native_0d15a66820c724f3(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0d15a66820c724f3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0d15a66820c724f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0D15A66820C724F3,
        GROUP_NAME,
        "count_rust_s_1_0_9_0d15a66820c724f3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0d15a66820c724f3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0d15a66820c724f3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0d15a66820c724f3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0d15a66820c724f3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0d15a66820c724f3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0d15a66820c724f3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0d15a66820c724f3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0d15a66820c724f3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0d15a66820c724f3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0d15a66820c724f3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0d15a66820c724f3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0d15a66820c724f3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0d15a66820c724f3)]
    fn reference_0d15a66820c724f3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0d15a66820c724f3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1730b83af38e44d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1730B83AF38E44D8,
        GROUP_NAME,
        "count_rust_begin_rsa_private_key_1730b83af38e44d8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1730b83af38e44d8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1730b83af38e44d8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1730b83af38e44d8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1730b83af38e44d8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1730b83af38e44d8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1730b83af38e44d8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1730b83af38e44d8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1730b83af38e44d8)]
    #[bench::space_run(args = (8usize), setup = setup_native_1730b83af38e44d8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1730b83af38e44d8)]
    #[bench::alternating(args = (10usize), setup = setup_native_1730b83af38e44d8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1730b83af38e44d8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1730b83af38e44d8)]
    fn native_1730b83af38e44d8(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1730b83af38e44d8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1730b83af38e44d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1730B83AF38E44D8,
        GROUP_NAME,
        "count_rust_begin_rsa_private_key_1730b83af38e44d8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1730b83af38e44d8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1730b83af38e44d8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1730b83af38e44d8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1730b83af38e44d8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1730b83af38e44d8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1730b83af38e44d8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1730b83af38e44d8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1730b83af38e44d8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1730b83af38e44d8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1730b83af38e44d8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1730b83af38e44d8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1730b83af38e44d8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1730b83af38e44d8)]
    fn reference_1730b83af38e44d8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1730b83af38e44d8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5c3189a7b1515358(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5C3189A7B1515358,
        GROUP_NAME,
        "count_rust_begin_ec_private_key_5c3189a7b1515358"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5c3189a7b1515358)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5c3189a7b1515358)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5c3189a7b1515358)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5c3189a7b1515358)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5c3189a7b1515358)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5c3189a7b1515358)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5c3189a7b1515358)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5c3189a7b1515358)]
    #[bench::space_run(args = (8usize), setup = setup_native_5c3189a7b1515358)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5c3189a7b1515358)]
    #[bench::alternating(args = (10usize), setup = setup_native_5c3189a7b1515358)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5c3189a7b1515358)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5c3189a7b1515358)]
    fn native_5c3189a7b1515358(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5c3189a7b1515358"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5c3189a7b1515358(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5C3189A7B1515358,
        GROUP_NAME,
        "count_rust_begin_ec_private_key_5c3189a7b1515358"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5c3189a7b1515358)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5c3189a7b1515358)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5c3189a7b1515358)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5c3189a7b1515358)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5c3189a7b1515358)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5c3189a7b1515358)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5c3189a7b1515358)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5c3189a7b1515358)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5c3189a7b1515358)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5c3189a7b1515358)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5c3189a7b1515358)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5c3189a7b1515358)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5c3189a7b1515358)]
    fn reference_5c3189a7b1515358(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5c3189a7b1515358"
        );
        std::hint::black_box(result)
    }
    fn setup_native_60465785af065c98(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_60465785AF065C98,
        GROUP_NAME,
        "count_rust_begin_dsa_private_key_60465785af065c98"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_60465785af065c98)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_60465785af065c98)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_60465785af065c98)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_60465785af065c98)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_60465785af065c98)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_60465785af065c98)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_60465785af065c98)]
    #[bench::zero_run(args = (7usize), setup = setup_native_60465785af065c98)]
    #[bench::space_run(args = (8usize), setup = setup_native_60465785af065c98)]
    #[bench::newline_run(args = (9usize), setup = setup_native_60465785af065c98)]
    #[bench::alternating(args = (10usize), setup = setup_native_60465785af065c98)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_60465785af065c98)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_60465785af065c98)]
    fn native_60465785af065c98(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_60465785af065c98"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_60465785af065c98(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_60465785AF065C98,
        GROUP_NAME,
        "count_rust_begin_dsa_private_key_60465785af065c98"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_60465785af065c98)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_60465785af065c98)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_60465785af065c98)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_60465785af065c98)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_60465785af065c98)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_60465785af065c98)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_60465785af065c98)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_60465785af065c98)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_60465785af065c98)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_60465785af065c98)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_60465785af065c98)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_60465785af065c98)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_60465785af065c98)]
    fn reference_60465785af065c98(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_60465785af065c98"
        );
        std::hint::black_box(result)
    }
    fn setup_native_84830068e7cc6e88(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_84830068E7CC6E88,
        GROUP_NAME,
        "count_rust_begin_private_key_r_84830068e7cc6e88"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_84830068e7cc6e88)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_84830068e7cc6e88)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_84830068e7cc6e88)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_84830068e7cc6e88)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_84830068e7cc6e88)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_84830068e7cc6e88)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_84830068e7cc6e88)]
    #[bench::zero_run(args = (7usize), setup = setup_native_84830068e7cc6e88)]
    #[bench::space_run(args = (8usize), setup = setup_native_84830068e7cc6e88)]
    #[bench::newline_run(args = (9usize), setup = setup_native_84830068e7cc6e88)]
    #[bench::alternating(args = (10usize), setup = setup_native_84830068e7cc6e88)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_84830068e7cc6e88)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_84830068e7cc6e88)]
    fn native_84830068e7cc6e88(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_84830068e7cc6e88"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_84830068e7cc6e88(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_84830068E7CC6E88,
        GROUP_NAME,
        "count_rust_begin_private_key_r_84830068e7cc6e88"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_84830068e7cc6e88)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_84830068e7cc6e88)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_84830068e7cc6e88)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_84830068e7cc6e88)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_84830068e7cc6e88)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_84830068e7cc6e88)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_84830068e7cc6e88)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_84830068e7cc6e88)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_84830068e7cc6e88)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_84830068e7cc6e88)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_84830068e7cc6e88)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_84830068e7cc6e88)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_84830068e7cc6e88)]
    fn reference_84830068e7cc6e88(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_84830068e7cc6e88"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b23e477d9d01d548(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B23E477D9D01D548,
        GROUP_NAME,
        "count_rust_begin_openssh_private_key_b23e477d9d01d548"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b23e477d9d01d548)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b23e477d9d01d548)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b23e477d9d01d548)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b23e477d9d01d548)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b23e477d9d01d548)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b23e477d9d01d548)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b23e477d9d01d548)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b23e477d9d01d548)]
    #[bench::space_run(args = (8usize), setup = setup_native_b23e477d9d01d548)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b23e477d9d01d548)]
    #[bench::alternating(args = (10usize), setup = setup_native_b23e477d9d01d548)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b23e477d9d01d548)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b23e477d9d01d548)]
    fn native_b23e477d9d01d548(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b23e477d9d01d548"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b23e477d9d01d548(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B23E477D9D01D548,
        GROUP_NAME,
        "count_rust_begin_openssh_private_key_b23e477d9d01d548"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b23e477d9d01d548)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b23e477d9d01d548)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b23e477d9d01d548)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b23e477d9d01d548)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b23e477d9d01d548)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b23e477d9d01d548)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b23e477d9d01d548)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b23e477d9d01d548)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b23e477d9d01d548)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b23e477d9d01d548)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b23e477d9d01d548)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b23e477d9d01d548)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b23e477d9d01d548)]
    fn reference_b23e477d9d01d548(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b23e477d9d01d548"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ce39c2aed346ff58(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CE39C2AED346FF58,
        GROUP_NAME,
        "count_rust_begin_encrypted_private_key_ce39c2aed346ff58"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ce39c2aed346ff58)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ce39c2aed346ff58)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ce39c2aed346ff58)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ce39c2aed346ff58)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ce39c2aed346ff58)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ce39c2aed346ff58)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ce39c2aed346ff58)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ce39c2aed346ff58)]
    #[bench::space_run(args = (8usize), setup = setup_native_ce39c2aed346ff58)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ce39c2aed346ff58)]
    #[bench::alternating(args = (10usize), setup = setup_native_ce39c2aed346ff58)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ce39c2aed346ff58)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ce39c2aed346ff58)]
    fn native_ce39c2aed346ff58(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ce39c2aed346ff58"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ce39c2aed346ff58(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CE39C2AED346FF58,
        GROUP_NAME,
        "count_rust_begin_encrypted_private_key_ce39c2aed346ff58"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ce39c2aed346ff58)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ce39c2aed346ff58)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ce39c2aed346ff58)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ce39c2aed346ff58)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ce39c2aed346ff58)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ce39c2aed346ff58)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ce39c2aed346ff58)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ce39c2aed346ff58)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ce39c2aed346ff58)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ce39c2aed346ff58)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ce39c2aed346ff58)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ce39c2aed346ff58)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ce39c2aed346ff58)]
    fn reference_ce39c2aed346ff58(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ce39c2aed346ff58"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cad5b871bb15a6f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CAD5B871BB15A6F5,
        GROUP_NAME,
        "count_rust_language_plpgsql_t_r_cad5b871bb15a6f5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cad5b871bb15a6f5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cad5b871bb15a6f5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cad5b871bb15a6f5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cad5b871bb15a6f5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cad5b871bb15a6f5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cad5b871bb15a6f5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cad5b871bb15a6f5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cad5b871bb15a6f5)]
    #[bench::space_run(args = (8usize), setup = setup_native_cad5b871bb15a6f5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cad5b871bb15a6f5)]
    #[bench::alternating(args = (10usize), setup = setup_native_cad5b871bb15a6f5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cad5b871bb15a6f5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cad5b871bb15a6f5)]
    fn native_cad5b871bb15a6f5(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cad5b871bb15a6f5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cad5b871bb15a6f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CAD5B871BB15A6F5,
        GROUP_NAME,
        "count_rust_language_plpgsql_t_r_cad5b871bb15a6f5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cad5b871bb15a6f5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cad5b871bb15a6f5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cad5b871bb15a6f5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cad5b871bb15a6f5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cad5b871bb15a6f5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cad5b871bb15a6f5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cad5b871bb15a6f5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cad5b871bb15a6f5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cad5b871bb15a6f5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cad5b871bb15a6f5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cad5b871bb15a6f5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cad5b871bb15a6f5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cad5b871bb15a6f5)]
    fn reference_cad5b871bb15a6f5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cad5b871bb15a6f5"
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
                criterion::BenchmarkId::new(NATIVE_9352F6B751C17362.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9352f6b751c17362(regime);
                    bencher.iter(|| native_9352f6b751c17362(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9352F6B751C17362.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9352f6b751c17362(regime);
                    bencher.iter(|| reference_9352f6b751c17362(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F8121170DCF58C71.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f8121170dcf58c71(regime);
                    bencher.iter(|| native_f8121170dcf58c71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F8121170DCF58C71.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f8121170dcf58c71(regime);
                    bencher.iter(|| reference_f8121170dcf58c71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B3D9E7F586B0F9E8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b3d9e7f586b0f9e8(regime);
                    bencher.iter(|| native_b3d9e7f586b0f9e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B3D9E7F586B0F9E8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b3d9e7f586b0f9e8(regime);
                    bencher.iter(|| reference_b3d9e7f586b0f9e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0D15A66820C724F3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0d15a66820c724f3(regime);
                    bencher.iter(|| native_0d15a66820c724f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0D15A66820C724F3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0d15a66820c724f3(regime);
                    bencher.iter(|| reference_0d15a66820c724f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1730B83AF38E44D8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1730b83af38e44d8(regime);
                    bencher.iter(|| native_1730b83af38e44d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1730B83AF38E44D8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1730b83af38e44d8(regime);
                    bencher.iter(|| reference_1730b83af38e44d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5C3189A7B1515358.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5c3189a7b1515358(regime);
                    bencher.iter(|| native_5c3189a7b1515358(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5C3189A7B1515358.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5c3189a7b1515358(regime);
                    bencher.iter(|| reference_5c3189a7b1515358(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_60465785AF065C98.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_60465785af065c98(regime);
                    bencher.iter(|| native_60465785af065c98(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_60465785AF065C98.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_60465785af065c98(regime);
                    bencher.iter(|| reference_60465785af065c98(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_84830068E7CC6E88.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_84830068e7cc6e88(regime);
                    bencher.iter(|| native_84830068e7cc6e88(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_84830068E7CC6E88.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_84830068e7cc6e88(regime);
                    bencher.iter(|| reference_84830068e7cc6e88(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B23E477D9D01D548.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b23e477d9d01d548(regime);
                    bencher.iter(|| native_b23e477d9d01d548(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B23E477D9D01D548.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b23e477d9d01d548(regime);
                    bencher.iter(|| reference_b23e477d9d01d548(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CE39C2AED346FF58.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ce39c2aed346ff58(regime);
                    bencher.iter(|| native_ce39c2aed346ff58(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CE39C2AED346FF58.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ce39c2aed346ff58(regime);
                    bencher.iter(|| reference_ce39c2aed346ff58(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CAD5B871BB15A6F5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cad5b871bb15a6f5(regime);
                    bencher.iter(|| native_cad5b871bb15a6f5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CAD5B871BB15A6F5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cad5b871bb15a6f5(regime);
                    bencher.iter(|| reference_cad5b871bb15a6f5(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_9352F6B751C17362 , REFERENCE_9352F6B751C17362 , NATIVE_F8121170DCF58C71 , REFERENCE_F8121170DCF58C71 , NATIVE_B3D9E7F586B0F9E8 , REFERENCE_B3D9E7F586B0F9E8 , NATIVE_0D15A66820C724F3 , REFERENCE_0D15A66820C724F3 , NATIVE_1730B83AF38E44D8 , REFERENCE_1730B83AF38E44D8 , NATIVE_5C3189A7B1515358 , REFERENCE_5C3189A7B1515358 , NATIVE_60465785AF065C98 , REFERENCE_60465785AF065C98 , NATIVE_84830068E7CC6E88 , REFERENCE_84830068E7CC6E88 , NATIVE_B23E477D9D01D548 , REFERENCE_B23E477D9D01D548 , NATIVE_CE39C2AED346FF58 , REFERENCE_CE39C2AED346FF58 , NATIVE_CAD5B871BB15A6F5 , REFERENCE_CAD5B871BB15A6F5] , } , } ,);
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
