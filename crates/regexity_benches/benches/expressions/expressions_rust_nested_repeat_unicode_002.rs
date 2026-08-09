//! Count workloads for related rust expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_rust_nested_repeat_unicode_002";
regexity::regex!(
    Native0,
    "(?:/\\*(?:\\s*\\r?\\n(?://)?)?(?:\\s*[#@]\\s*sourceMappingURL\\s*=\\s*([^\\s'\"]*)\\s*)\\s*\\*/|//(?:\\s*[#@]\\s*sourceMappingURL\\s*=\\s*([^\\s'\"]*)\\s*))\\s*",
    dialect = Rust
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Native1,
    "(?:scp|rsync)\\s+.*?(?:\\S+@)?([a-zA-Z0-9][\\w.-]+):",
    dialect = Rust
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Native2,
    "(?:Path|Query|Json|Form)\\(\\s*(?:mut\\s+)?([a-z_][a-z0-9_]*)\\s*\\)\\s*:",
    dialect = Rust
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Native3, "(?:Home\\s*[>»]\\s*|[>»]\\s*){2,}", dialect = Rust);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Native4, "(\\s.*)?", dialect = Rust);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Native5,
    "(/\\*([^*]|\\*+[^*/*])*\\*+/)|(--[^\\n]*\\n)",
    dialect = Rust
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Native6,
    "\\[--\\]|\\[-\\w\\s+<\\w+>\\.\\.\\.\\]|\\[?<[\\w|\\-]+>(?:\\.{3})?\\]?|\\[[\\w\\s:§|\\-.]+\\]|\\s+[\\$>][^\\n]+|\\*[^*\\n]+\\*",
    dialect = Rust
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
static ENTRIES: [support::Entry; 7usize] = [
    support::Entry {
        local: 0usize,
        index: 881usize,
        id: "dcf58163a4a97843",
        pattern: "(?:/\\*(?:\\s*\\r?\\n(?://)?)?(?:\\s*[#@]\\s*sourceMappingURL\\s*=\\s*([^\\s'\"]*)\\s*)\\s*\\*/|//(?:\\s*[#@]\\s*sourceMappingURL\\s*=\\s*([^\\s'\"]*)\\s*))\\s*",
        engine: "Rust regex",
        url: "https://github.com/web-infra-dev/rspack/blob/19f07b50cccabb05ec3eae47c79fb4d0a6889d11/crates/rspack_core/src/utils/extract_source_map.rs#L36",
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
        index: 14160usize,
        id: "206f57381cd472a0",
        pattern: "(?:scp|rsync)\\s+.*?(?:\\S+@)?([a-zA-Z0-9][\\w.-]+):",
        engine: "Rust regex",
        url: "https://github.com/aaif-goose/goose/blob/8ae4e4ba02836529790f47109b8785e8b42843a7/crates/goose/src/security/egress_inspector.rs#L104",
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
        index: 14621usize,
        id: "a85d25810253cbec",
        pattern: "(?:Path|Query|Json|Form)\\(\\s*(?:mut\\s+)?([a-z_][a-z0-9_]*)\\s*\\)\\s*:",
        engine: "Rust regex",
        url: "https://github.com/IBMark/verum/blob/c5e5a83dfdf85ed8d8dc21cd42c285a09201833c/crates/verum-lumen/src/taint.rs#L604",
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
        index: 14281usize,
        id: "ec8538a761e73167",
        pattern: "(?:Home\\s*[>»]\\s*|[>»]\\s*){2,}",
        engine: "Rust regex",
        url: "https://github.com/xberg-io/xberg/blob/3025e8cbb22bd653443428a4ac352489a7f9b831/crates/xberg/src/text/quality.rs#L56",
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
        index: 14419usize,
        id: "680f700f6f59f696",
        pattern: "(\\s.*)?",
        engine: "Rust regex",
        url: "https://github.com/Luohao-Yan/warp-cn/blob/8d170892d4de4ee8494923d7d65d93fcc1f592c4/crates/cloud_object_models/src/ai_execution_profile.rs#L300",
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
        index: 14507usize,
        id: "bb6f20ac3aaaedeb",
        pattern: "(/\\*([^*]|\\*+[^*/*])*\\*+/)|(--[^\\n]*\\n)",
        engine: "Rust regex",
        url: "https://github.com/apecloud/ape-dts/blob/0a3fe33c9f9482b56bb9e1f7e0344b7e9e6caa10/dt-common/src/meta/ddl_meta/ddl_parser.rs#L80",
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
        index: 7372usize,
        id: "70bf0d351c44a9e1",
        pattern: "\\[--\\]|\\[-\\w\\s+<\\w+>\\.\\.\\.\\]|\\[?<[\\w|\\-]+>(?:\\.{3})?\\]?|\\[[\\w\\s:§|\\-.]+\\]|\\s+[\\$>][^\\n]+|\\*[^*\\n]+\\*",
        engine: "Rust regex",
        url: "https://github.com/medialab/xan/blob/60a89e5e2644400dec0f227f0d75ef3962ef92ed/src/util.rs#L63",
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
];
mod measurements {
    use super::*;
    fn setup_native_dcf58163a4a97843(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DCF58163A4A97843,
        GROUP_NAME,
        "count_rust_s_r_n_s_dcf58163a4a97843"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dcf58163a4a97843)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dcf58163a4a97843)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dcf58163a4a97843)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dcf58163a4a97843)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dcf58163a4a97843)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dcf58163a4a97843)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dcf58163a4a97843)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dcf58163a4a97843)]
    #[bench::space_run(args = (8usize), setup = setup_native_dcf58163a4a97843)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dcf58163a4a97843)]
    #[bench::alternating(args = (10usize), setup = setup_native_dcf58163a4a97843)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dcf58163a4a97843)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dcf58163a4a97843)]
    fn native_dcf58163a4a97843(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dcf58163a4a97843"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dcf58163a4a97843(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DCF58163A4A97843,
        GROUP_NAME,
        "count_rust_s_r_n_s_dcf58163a4a97843"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dcf58163a4a97843)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dcf58163a4a97843)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dcf58163a4a97843)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dcf58163a4a97843)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dcf58163a4a97843)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dcf58163a4a97843)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dcf58163a4a97843)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dcf58163a4a97843)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dcf58163a4a97843)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dcf58163a4a97843)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dcf58163a4a97843)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dcf58163a4a97843)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dcf58163a4a97843)]
    fn reference_dcf58163a4a97843(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dcf58163a4a97843"
        );
        std::hint::black_box(result)
    }
    fn setup_native_206f57381cd472a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_206F57381CD472A0,
        GROUP_NAME,
        "count_rust_scp_rsync_s_s_206f57381cd472a0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_206f57381cd472a0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_206f57381cd472a0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_206f57381cd472a0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_206f57381cd472a0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_206f57381cd472a0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_206f57381cd472a0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_206f57381cd472a0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_206f57381cd472a0)]
    #[bench::space_run(args = (8usize), setup = setup_native_206f57381cd472a0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_206f57381cd472a0)]
    #[bench::alternating(args = (10usize), setup = setup_native_206f57381cd472a0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_206f57381cd472a0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_206f57381cd472a0)]
    fn native_206f57381cd472a0(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_206f57381cd472a0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_206f57381cd472a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_206F57381CD472A0,
        GROUP_NAME,
        "count_rust_scp_rsync_s_s_206f57381cd472a0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_206f57381cd472a0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_206f57381cd472a0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_206f57381cd472a0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_206f57381cd472a0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_206f57381cd472a0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_206f57381cd472a0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_206f57381cd472a0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_206f57381cd472a0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_206f57381cd472a0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_206f57381cd472a0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_206f57381cd472a0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_206f57381cd472a0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_206f57381cd472a0)]
    fn reference_206f57381cd472a0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_206f57381cd472a0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a85d25810253cbec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A85D25810253CBEC,
        GROUP_NAME,
        "count_rust_path_query_json_form_a85d25810253cbec"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a85d25810253cbec)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a85d25810253cbec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a85d25810253cbec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a85d25810253cbec)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a85d25810253cbec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a85d25810253cbec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a85d25810253cbec)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a85d25810253cbec)]
    #[bench::space_run(args = (8usize), setup = setup_native_a85d25810253cbec)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a85d25810253cbec)]
    #[bench::alternating(args = (10usize), setup = setup_native_a85d25810253cbec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a85d25810253cbec)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a85d25810253cbec)]
    fn native_a85d25810253cbec(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a85d25810253cbec"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a85d25810253cbec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A85D25810253CBEC,
        GROUP_NAME,
        "count_rust_path_query_json_form_a85d25810253cbec"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a85d25810253cbec)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a85d25810253cbec)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a85d25810253cbec)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a85d25810253cbec)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a85d25810253cbec)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a85d25810253cbec)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a85d25810253cbec)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a85d25810253cbec)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a85d25810253cbec)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a85d25810253cbec)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a85d25810253cbec)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a85d25810253cbec)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a85d25810253cbec)]
    fn reference_a85d25810253cbec(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a85d25810253cbec"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ec8538a761e73167(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EC8538A761E73167,
        GROUP_NAME,
        "count_rust_home_s_s_s_ec8538a761e73167"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ec8538a761e73167)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ec8538a761e73167)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ec8538a761e73167)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ec8538a761e73167)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ec8538a761e73167)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ec8538a761e73167)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ec8538a761e73167)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ec8538a761e73167)]
    #[bench::space_run(args = (8usize), setup = setup_native_ec8538a761e73167)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ec8538a761e73167)]
    #[bench::alternating(args = (10usize), setup = setup_native_ec8538a761e73167)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ec8538a761e73167)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ec8538a761e73167)]
    fn native_ec8538a761e73167(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ec8538a761e73167"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ec8538a761e73167(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EC8538A761E73167,
        GROUP_NAME,
        "count_rust_home_s_s_s_ec8538a761e73167"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ec8538a761e73167)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ec8538a761e73167)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ec8538a761e73167)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ec8538a761e73167)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ec8538a761e73167)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ec8538a761e73167)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ec8538a761e73167)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ec8538a761e73167)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ec8538a761e73167)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ec8538a761e73167)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ec8538a761e73167)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ec8538a761e73167)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ec8538a761e73167)]
    fn reference_ec8538a761e73167(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ec8538a761e73167"
        );
        std::hint::black_box(result)
    }
    fn setup_native_680f700f6f59f696(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_680F700F6F59F696, GROUP_NAME, "count_rust_s_680f700f6f59f696")]
    #[bench::empty(args = (0usize), setup = setup_native_680f700f6f59f696)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_680f700f6f59f696)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_680f700f6f59f696)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_680f700f6f59f696)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_680f700f6f59f696)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_680f700f6f59f696)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_680f700f6f59f696)]
    #[bench::zero_run(args = (7usize), setup = setup_native_680f700f6f59f696)]
    #[bench::space_run(args = (8usize), setup = setup_native_680f700f6f59f696)]
    #[bench::newline_run(args = (9usize), setup = setup_native_680f700f6f59f696)]
    #[bench::alternating(args = (10usize), setup = setup_native_680f700f6f59f696)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_680f700f6f59f696)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_680f700f6f59f696)]
    fn native_680f700f6f59f696(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_680f700f6f59f696"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_680f700f6f59f696(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_680F700F6F59F696,
        GROUP_NAME,
        "count_rust_s_680f700f6f59f696"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_680f700f6f59f696)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_680f700f6f59f696)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_680f700f6f59f696)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_680f700f6f59f696)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_680f700f6f59f696)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_680f700f6f59f696)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_680f700f6f59f696)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_680f700f6f59f696)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_680f700f6f59f696)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_680f700f6f59f696)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_680f700f6f59f696)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_680f700f6f59f696)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_680f700f6f59f696)]
    fn reference_680f700f6f59f696(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_680f700f6f59f696"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bb6f20ac3aaaedeb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_BB6F20AC3AAAEDEB, GROUP_NAME, "count_rust_n_n_bb6f20ac3aaaedeb")]
    #[bench::empty(args = (0usize), setup = setup_native_bb6f20ac3aaaedeb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bb6f20ac3aaaedeb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bb6f20ac3aaaedeb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bb6f20ac3aaaedeb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bb6f20ac3aaaedeb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bb6f20ac3aaaedeb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bb6f20ac3aaaedeb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bb6f20ac3aaaedeb)]
    #[bench::space_run(args = (8usize), setup = setup_native_bb6f20ac3aaaedeb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bb6f20ac3aaaedeb)]
    #[bench::alternating(args = (10usize), setup = setup_native_bb6f20ac3aaaedeb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bb6f20ac3aaaedeb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bb6f20ac3aaaedeb)]
    fn native_bb6f20ac3aaaedeb(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bb6f20ac3aaaedeb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bb6f20ac3aaaedeb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BB6F20AC3AAAEDEB,
        GROUP_NAME,
        "count_rust_n_n_bb6f20ac3aaaedeb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bb6f20ac3aaaedeb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bb6f20ac3aaaedeb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bb6f20ac3aaaedeb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bb6f20ac3aaaedeb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bb6f20ac3aaaedeb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bb6f20ac3aaaedeb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bb6f20ac3aaaedeb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bb6f20ac3aaaedeb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bb6f20ac3aaaedeb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bb6f20ac3aaaedeb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bb6f20ac3aaaedeb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bb6f20ac3aaaedeb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bb6f20ac3aaaedeb)]
    fn reference_bb6f20ac3aaaedeb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bb6f20ac3aaaedeb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_70bf0d351c44a9e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_70BF0D351C44A9E1,
        GROUP_NAME,
        "count_rust_w_s_w_w_70bf0d351c44a9e1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_70bf0d351c44a9e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_70bf0d351c44a9e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_70bf0d351c44a9e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_70bf0d351c44a9e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_70bf0d351c44a9e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_70bf0d351c44a9e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_70bf0d351c44a9e1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_70bf0d351c44a9e1)]
    #[bench::space_run(args = (8usize), setup = setup_native_70bf0d351c44a9e1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_70bf0d351c44a9e1)]
    #[bench::alternating(args = (10usize), setup = setup_native_70bf0d351c44a9e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_70bf0d351c44a9e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_70bf0d351c44a9e1)]
    fn native_70bf0d351c44a9e1(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_70bf0d351c44a9e1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_70bf0d351c44a9e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_70BF0D351C44A9E1,
        GROUP_NAME,
        "count_rust_w_s_w_w_70bf0d351c44a9e1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_70bf0d351c44a9e1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_70bf0d351c44a9e1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_70bf0d351c44a9e1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_70bf0d351c44a9e1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_70bf0d351c44a9e1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_70bf0d351c44a9e1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_70bf0d351c44a9e1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_70bf0d351c44a9e1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_70bf0d351c44a9e1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_70bf0d351c44a9e1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_70bf0d351c44a9e1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_70bf0d351c44a9e1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_70bf0d351c44a9e1)]
    fn reference_70bf0d351c44a9e1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_70bf0d351c44a9e1"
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
                criterion::BenchmarkId::new(NATIVE_DCF58163A4A97843.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dcf58163a4a97843(regime);
                    bencher.iter(|| native_dcf58163a4a97843(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DCF58163A4A97843.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dcf58163a4a97843(regime);
                    bencher.iter(|| reference_dcf58163a4a97843(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_206F57381CD472A0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_206f57381cd472a0(regime);
                    bencher.iter(|| native_206f57381cd472a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_206F57381CD472A0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_206f57381cd472a0(regime);
                    bencher.iter(|| reference_206f57381cd472a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A85D25810253CBEC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a85d25810253cbec(regime);
                    bencher.iter(|| native_a85d25810253cbec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A85D25810253CBEC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a85d25810253cbec(regime);
                    bencher.iter(|| reference_a85d25810253cbec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EC8538A761E73167.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ec8538a761e73167(regime);
                    bencher.iter(|| native_ec8538a761e73167(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EC8538A761E73167.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ec8538a761e73167(regime);
                    bencher.iter(|| reference_ec8538a761e73167(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_680F700F6F59F696.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_680f700f6f59f696(regime);
                    bencher.iter(|| native_680f700f6f59f696(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_680F700F6F59F696.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_680f700f6f59f696(regime);
                    bencher.iter(|| reference_680f700f6f59f696(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BB6F20AC3AAAEDEB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bb6f20ac3aaaedeb(regime);
                    bencher.iter(|| native_bb6f20ac3aaaedeb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BB6F20AC3AAAEDEB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bb6f20ac3aaaedeb(regime);
                    bencher.iter(|| reference_bb6f20ac3aaaedeb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_70BF0D351C44A9E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_70bf0d351c44a9e1(regime);
                    bencher.iter(|| native_70bf0d351c44a9e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_70BF0D351C44A9E1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_70bf0d351c44a9e1(regime);
                    bencher.iter(|| reference_70bf0d351c44a9e1(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_DCF58163A4A97843 , REFERENCE_DCF58163A4A97843 , NATIVE_206F57381CD472A0 , REFERENCE_206F57381CD472A0 , NATIVE_A85D25810253CBEC , REFERENCE_A85D25810253CBEC , NATIVE_EC8538A761E73167 , REFERENCE_EC8538A761E73167 , NATIVE_680F700F6F59F696 , REFERENCE_680F700F6F59F696 , NATIVE_BB6F20AC3AAAEDEB , REFERENCE_BB6F20AC3AAAEDEB , NATIVE_70BF0D351C44A9E1 , REFERENCE_70BF0D351C44A9E1] , } , } ,);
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
