//! Count workloads for related rust expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_rust_assertion_ascii_anchored_000";
regexity::regex!(Native0, "^$", dialect = Rust);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Native1, "^#CHROM\t", dialect = Rust);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Native2, "^START ", dialect = Rust);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Native3, "^foobar", dialect = Rust);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Native4, "^/blog", dialect = Rust);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Native5, "^\\[error\\]", dialect = Rust);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Native6, "^/docs", dialect = Rust);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Native7, "^\\{", dialect = Rust);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Native8, "^\\(\\*", dialect = Rust);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Native9, "^api$", dialect = Rust);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Native10, "^windows-x86_64$", dialect = Rust);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Native11, "\\bgzip\\b", dialect = Rust);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Native12, "\\bfind\\b", dialect = Rust);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Native13, "\\bnode\\b", dialect = Rust);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Native14, "\\bSHIPPED\\b", dialect = Rust);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Native15, "\\bWIP\\b", dialect = Rust);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Native16, "\\*\\)$", dialect = Rust);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Native17, "\\}$", dialect = Rust);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
static ENTRIES: [support::Entry; 18usize] = [
    support::Entry {
        local: 0usize,
        index: 14811usize,
        id: "0956f007b5e3fcdf",
        pattern: "^$",
        engine: "Rust regex",
        url: "https://github.com/yceffort/rust-markdownlint/blob/94823412f7376466e46bf6a6ecc4ec275c5895ab/crates/core/src/rules/md051.rs#L134",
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
        index: 8688usize,
        id: "2edabea351624ce0",
        pattern: "^#CHROM\t",
        engine: "Rust regex",
        url: "https://github.com/medialab/xan/blob/60a89e5e2644400dec0f227f0d75ef3962ef92ed/src/config.rs#L86",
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
        index: 14265usize,
        id: "76e4bcaa46b6ba09",
        pattern: "^START ",
        engine: "Rust regex",
        url: "https://github.com/vectordotdev/vector/blob/1f7f0a70af1a3562625a95bc441545fa2dd4eef8/src/line_agg.rs#L685",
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
        index: 14008usize,
        id: "b23c7f503295cfcc",
        pattern: "^foobar",
        engine: "Rust regex",
        url: "https://github.com/rust-lang/rust/blob/6bb812b714cce8e08864b7b569303f25ab08eaad/src/tools/clippy/clippy_lints/src/regex.rs#L94",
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
        index: 14004usize,
        id: "b42840878901e20a",
        pattern: "^/blog",
        engine: "Rust regex",
        url: "https://github.com/vercel/next.js/blob/7421a868ad7eb878efcaa27cbc280b39e72ed757/turbopack/crates/turbo-esregex/src/lib.rs#L322",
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
        index: 14210usize,
        id: "ba5c2061888ee3c5",
        pattern: "^\\[error\\]",
        engine: "Rust regex",
        url: "https://github.com/rtk-ai/rtk/blob/a93d63b9b99fbbdded5ce22cb83b9bc032b5b2a5/src/cmds/scala/sbt_cmd.rs#L43",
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
        index: 14002usize,
        id: "c1e39fbbfede6d25",
        pattern: "^/docs",
        engine: "Rust regex",
        url: "https://github.com/vercel/next.js/blob/7421a868ad7eb878efcaa27cbc280b39e72ed757/turbopack/crates/turbo-esregex/src/lib.rs#L308",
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
        index: 14111usize,
        id: "c375811a130926b4",
        pattern: "^\\{",
        engine: "Rust regex",
        url: "https://github.com/colbymchenry/codegraph/blob/6a056ec5db35172f9dc348f87b54ea415aa5169e/codegraph-kernel/src/docstring.rs#L53",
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
        index: 14109usize,
        id: "fed4e91efc5f667b",
        pattern: "^\\(\\*",
        engine: "Rust regex",
        url: "https://github.com/colbymchenry/codegraph/blob/6a056ec5db35172f9dc348f87b54ea415aa5169e/codegraph-kernel/src/docstring.rs#L51",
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
        index: 14295usize,
        id: "2421c138264efded",
        pattern: "^api$",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/9cfbc42126704c2cc8c358e85d89cec9482c9a9f/src/common/recordbatch/src/filter.rs#L826",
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
        index: 12952usize,
        id: "69c7af2a5a98caf8",
        pattern: "^windows-x86_64$",
        engine: "Rust regex",
        url: "https://github.com/facebook/buck2/blob/6200659522f23add84a9cd842e6689ba7556caca/app/buck2_core/src/provider/flavors.rs#L31",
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
        index: 14895usize,
        id: "4fd95676f51c98f5",
        pattern: "\\bgzip\\b",
        engine: "Rust regex",
        url: "https://github.com/nitra/7n-rules/blob/40af57694a1eba7dde1dd324e48cebd4a0aade45/crates/rules-core/src/concerns/nginx_default_tpl_template.rs#L170",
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
        index: 14894usize,
        id: "82565a710ccaff2a",
        pattern: "\\bfind\\b",
        engine: "Rust regex",
        url: "https://github.com/nitra/7n-rules/blob/40af57694a1eba7dde1dd324e48cebd4a0aade45/crates/rules-core/src/concerns/nginx_default_tpl_template.rs#L168",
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
        index: 14690usize,
        id: "d3deef0ec9a53555",
        pattern: "\\bnode\\b",
        engine: "Rust regex",
        url: "https://github.com/Dylanmurzello/zed-android-port/blob/1755a0d45865f985bbfa27f65350a840c7df52d2/crates/language/src/buffer_tests.rs#L252",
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
        index: 14702usize,
        id: "d9ee975fcfaa31f8",
        pattern: "\\bSHIPPED\\b",
        engine: "Rust regex",
        url: "https://github.com/fluree/db/blob/54ab2f7c1b071f02aafdbeb660318f1859617a97/fluree-db-memory/src/audit.rs#L349",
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
        index: 14703usize,
        id: "e2ad9dae6cc8023b",
        pattern: "\\bWIP\\b",
        engine: "Rust regex",
        url: "https://github.com/fluree/db/blob/54ab2f7c1b071f02aafdbeb660318f1859617a97/fluree-db-memory/src/audit.rs#L350",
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
        index: 14110usize,
        id: "95491c80fac30438",
        pattern: "\\*\\)$",
        engine: "Rust regex",
        url: "https://github.com/colbymchenry/codegraph/blob/6a056ec5db35172f9dc348f87b54ea415aa5169e/codegraph-kernel/src/docstring.rs#L52",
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
        index: 14112usize,
        id: "b1e8741a09078a02",
        pattern: "\\}$",
        engine: "Rust regex",
        url: "https://github.com/colbymchenry/codegraph/blob/6a056ec5db35172f9dc348f87b54ea415aa5169e/codegraph-kernel/src/docstring.rs#L54",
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
    fn setup_native_0956f007b5e3fcdf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0956F007B5E3FCDF,
        GROUP_NAME,
        "count_rust_pattern_0956f007b5e3fcdf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0956f007b5e3fcdf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0956f007b5e3fcdf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0956f007b5e3fcdf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0956f007b5e3fcdf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0956f007b5e3fcdf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0956f007b5e3fcdf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0956f007b5e3fcdf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0956f007b5e3fcdf)]
    #[bench::space_run(args = (8usize), setup = setup_native_0956f007b5e3fcdf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0956f007b5e3fcdf)]
    #[bench::alternating(args = (10usize), setup = setup_native_0956f007b5e3fcdf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0956f007b5e3fcdf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0956f007b5e3fcdf)]
    fn native_0956f007b5e3fcdf(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0956f007b5e3fcdf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0956f007b5e3fcdf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0956F007B5E3FCDF,
        GROUP_NAME,
        "count_rust_pattern_0956f007b5e3fcdf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0956f007b5e3fcdf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0956f007b5e3fcdf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0956f007b5e3fcdf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0956f007b5e3fcdf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0956f007b5e3fcdf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0956f007b5e3fcdf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0956f007b5e3fcdf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0956f007b5e3fcdf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0956f007b5e3fcdf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0956f007b5e3fcdf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0956f007b5e3fcdf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0956f007b5e3fcdf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0956f007b5e3fcdf)]
    fn reference_0956f007b5e3fcdf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0956f007b5e3fcdf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2edabea351624ce0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2EDABEA351624CE0,
        GROUP_NAME,
        "count_rust_chrom_2edabea351624ce0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2edabea351624ce0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2edabea351624ce0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2edabea351624ce0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2edabea351624ce0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2edabea351624ce0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2edabea351624ce0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2edabea351624ce0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2edabea351624ce0)]
    #[bench::space_run(args = (8usize), setup = setup_native_2edabea351624ce0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2edabea351624ce0)]
    #[bench::alternating(args = (10usize), setup = setup_native_2edabea351624ce0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2edabea351624ce0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2edabea351624ce0)]
    fn native_2edabea351624ce0(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2edabea351624ce0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2edabea351624ce0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2EDABEA351624CE0,
        GROUP_NAME,
        "count_rust_chrom_2edabea351624ce0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2edabea351624ce0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2edabea351624ce0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2edabea351624ce0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2edabea351624ce0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2edabea351624ce0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2edabea351624ce0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2edabea351624ce0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2edabea351624ce0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2edabea351624ce0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2edabea351624ce0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2edabea351624ce0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2edabea351624ce0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2edabea351624ce0)]
    fn reference_2edabea351624ce0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2edabea351624ce0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_76e4bcaa46b6ba09(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_76E4BCAA46B6BA09,
        GROUP_NAME,
        "count_rust_start_76e4bcaa46b6ba09"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_76e4bcaa46b6ba09)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_76e4bcaa46b6ba09)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_76e4bcaa46b6ba09)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_76e4bcaa46b6ba09)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_76e4bcaa46b6ba09)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_76e4bcaa46b6ba09)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_76e4bcaa46b6ba09)]
    #[bench::zero_run(args = (7usize), setup = setup_native_76e4bcaa46b6ba09)]
    #[bench::space_run(args = (8usize), setup = setup_native_76e4bcaa46b6ba09)]
    #[bench::newline_run(args = (9usize), setup = setup_native_76e4bcaa46b6ba09)]
    #[bench::alternating(args = (10usize), setup = setup_native_76e4bcaa46b6ba09)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_76e4bcaa46b6ba09)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_76e4bcaa46b6ba09)]
    fn native_76e4bcaa46b6ba09(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_76e4bcaa46b6ba09"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_76e4bcaa46b6ba09(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_76E4BCAA46B6BA09,
        GROUP_NAME,
        "count_rust_start_76e4bcaa46b6ba09"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_76e4bcaa46b6ba09)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_76e4bcaa46b6ba09)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_76e4bcaa46b6ba09)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_76e4bcaa46b6ba09)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_76e4bcaa46b6ba09)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_76e4bcaa46b6ba09)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_76e4bcaa46b6ba09)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_76e4bcaa46b6ba09)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_76e4bcaa46b6ba09)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_76e4bcaa46b6ba09)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_76e4bcaa46b6ba09)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_76e4bcaa46b6ba09)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_76e4bcaa46b6ba09)]
    fn reference_76e4bcaa46b6ba09(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_76e4bcaa46b6ba09"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b23c7f503295cfcc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B23C7F503295CFCC,
        GROUP_NAME,
        "count_rust_foobar_b23c7f503295cfcc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b23c7f503295cfcc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b23c7f503295cfcc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b23c7f503295cfcc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b23c7f503295cfcc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b23c7f503295cfcc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b23c7f503295cfcc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b23c7f503295cfcc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b23c7f503295cfcc)]
    #[bench::space_run(args = (8usize), setup = setup_native_b23c7f503295cfcc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b23c7f503295cfcc)]
    #[bench::alternating(args = (10usize), setup = setup_native_b23c7f503295cfcc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b23c7f503295cfcc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b23c7f503295cfcc)]
    fn native_b23c7f503295cfcc(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b23c7f503295cfcc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b23c7f503295cfcc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B23C7F503295CFCC,
        GROUP_NAME,
        "count_rust_foobar_b23c7f503295cfcc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b23c7f503295cfcc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b23c7f503295cfcc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b23c7f503295cfcc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b23c7f503295cfcc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b23c7f503295cfcc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b23c7f503295cfcc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b23c7f503295cfcc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b23c7f503295cfcc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b23c7f503295cfcc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b23c7f503295cfcc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b23c7f503295cfcc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b23c7f503295cfcc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b23c7f503295cfcc)]
    fn reference_b23c7f503295cfcc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b23c7f503295cfcc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b42840878901e20a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B42840878901E20A,
        GROUP_NAME,
        "count_rust_blog_b42840878901e20a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b42840878901e20a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b42840878901e20a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b42840878901e20a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b42840878901e20a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b42840878901e20a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b42840878901e20a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b42840878901e20a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b42840878901e20a)]
    #[bench::space_run(args = (8usize), setup = setup_native_b42840878901e20a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b42840878901e20a)]
    #[bench::alternating(args = (10usize), setup = setup_native_b42840878901e20a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b42840878901e20a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b42840878901e20a)]
    fn native_b42840878901e20a(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b42840878901e20a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b42840878901e20a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B42840878901E20A,
        GROUP_NAME,
        "count_rust_blog_b42840878901e20a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b42840878901e20a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b42840878901e20a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b42840878901e20a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b42840878901e20a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b42840878901e20a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b42840878901e20a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b42840878901e20a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b42840878901e20a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b42840878901e20a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b42840878901e20a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b42840878901e20a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b42840878901e20a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b42840878901e20a)]
    fn reference_b42840878901e20a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b42840878901e20a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ba5c2061888ee3c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BA5C2061888EE3C5,
        GROUP_NAME,
        "count_rust_error_ba5c2061888ee3c5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ba5c2061888ee3c5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ba5c2061888ee3c5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ba5c2061888ee3c5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ba5c2061888ee3c5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ba5c2061888ee3c5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ba5c2061888ee3c5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ba5c2061888ee3c5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ba5c2061888ee3c5)]
    #[bench::space_run(args = (8usize), setup = setup_native_ba5c2061888ee3c5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ba5c2061888ee3c5)]
    #[bench::alternating(args = (10usize), setup = setup_native_ba5c2061888ee3c5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ba5c2061888ee3c5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ba5c2061888ee3c5)]
    fn native_ba5c2061888ee3c5(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ba5c2061888ee3c5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ba5c2061888ee3c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BA5C2061888EE3C5,
        GROUP_NAME,
        "count_rust_error_ba5c2061888ee3c5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ba5c2061888ee3c5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ba5c2061888ee3c5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ba5c2061888ee3c5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ba5c2061888ee3c5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ba5c2061888ee3c5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ba5c2061888ee3c5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ba5c2061888ee3c5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ba5c2061888ee3c5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ba5c2061888ee3c5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ba5c2061888ee3c5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ba5c2061888ee3c5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ba5c2061888ee3c5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ba5c2061888ee3c5)]
    fn reference_ba5c2061888ee3c5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ba5c2061888ee3c5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c1e39fbbfede6d25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C1E39FBBFEDE6D25,
        GROUP_NAME,
        "count_rust_docs_c1e39fbbfede6d25"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c1e39fbbfede6d25)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c1e39fbbfede6d25)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c1e39fbbfede6d25)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c1e39fbbfede6d25)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c1e39fbbfede6d25)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c1e39fbbfede6d25)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c1e39fbbfede6d25)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c1e39fbbfede6d25)]
    #[bench::space_run(args = (8usize), setup = setup_native_c1e39fbbfede6d25)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c1e39fbbfede6d25)]
    #[bench::alternating(args = (10usize), setup = setup_native_c1e39fbbfede6d25)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c1e39fbbfede6d25)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c1e39fbbfede6d25)]
    fn native_c1e39fbbfede6d25(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c1e39fbbfede6d25"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c1e39fbbfede6d25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C1E39FBBFEDE6D25,
        GROUP_NAME,
        "count_rust_docs_c1e39fbbfede6d25"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c1e39fbbfede6d25)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c1e39fbbfede6d25)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c1e39fbbfede6d25)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c1e39fbbfede6d25)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c1e39fbbfede6d25)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c1e39fbbfede6d25)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c1e39fbbfede6d25)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c1e39fbbfede6d25)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c1e39fbbfede6d25)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c1e39fbbfede6d25)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c1e39fbbfede6d25)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c1e39fbbfede6d25)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c1e39fbbfede6d25)]
    fn reference_c1e39fbbfede6d25(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c1e39fbbfede6d25"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c375811a130926b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C375811A130926B4,
        GROUP_NAME,
        "count_rust_pattern_c375811a130926b4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c375811a130926b4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c375811a130926b4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c375811a130926b4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c375811a130926b4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c375811a130926b4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c375811a130926b4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c375811a130926b4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c375811a130926b4)]
    #[bench::space_run(args = (8usize), setup = setup_native_c375811a130926b4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c375811a130926b4)]
    #[bench::alternating(args = (10usize), setup = setup_native_c375811a130926b4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c375811a130926b4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c375811a130926b4)]
    fn native_c375811a130926b4(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c375811a130926b4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c375811a130926b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C375811A130926B4,
        GROUP_NAME,
        "count_rust_pattern_c375811a130926b4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c375811a130926b4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c375811a130926b4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c375811a130926b4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c375811a130926b4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c375811a130926b4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c375811a130926b4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c375811a130926b4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c375811a130926b4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c375811a130926b4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c375811a130926b4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c375811a130926b4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c375811a130926b4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c375811a130926b4)]
    fn reference_c375811a130926b4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c375811a130926b4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fed4e91efc5f667b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FED4E91EFC5F667B,
        GROUP_NAME,
        "count_rust_pattern_fed4e91efc5f667b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fed4e91efc5f667b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fed4e91efc5f667b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fed4e91efc5f667b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fed4e91efc5f667b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fed4e91efc5f667b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fed4e91efc5f667b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fed4e91efc5f667b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fed4e91efc5f667b)]
    #[bench::space_run(args = (8usize), setup = setup_native_fed4e91efc5f667b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fed4e91efc5f667b)]
    #[bench::alternating(args = (10usize), setup = setup_native_fed4e91efc5f667b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fed4e91efc5f667b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fed4e91efc5f667b)]
    fn native_fed4e91efc5f667b(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fed4e91efc5f667b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fed4e91efc5f667b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FED4E91EFC5F667B,
        GROUP_NAME,
        "count_rust_pattern_fed4e91efc5f667b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fed4e91efc5f667b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fed4e91efc5f667b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fed4e91efc5f667b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fed4e91efc5f667b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fed4e91efc5f667b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fed4e91efc5f667b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fed4e91efc5f667b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fed4e91efc5f667b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fed4e91efc5f667b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fed4e91efc5f667b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fed4e91efc5f667b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fed4e91efc5f667b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fed4e91efc5f667b)]
    fn reference_fed4e91efc5f667b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fed4e91efc5f667b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2421c138264efded(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_2421C138264EFDED, GROUP_NAME, "count_rust_api_2421c138264efded")]
    #[bench::empty(args = (0usize), setup = setup_native_2421c138264efded)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2421c138264efded)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2421c138264efded)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2421c138264efded)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2421c138264efded)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2421c138264efded)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2421c138264efded)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2421c138264efded)]
    #[bench::space_run(args = (8usize), setup = setup_native_2421c138264efded)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2421c138264efded)]
    #[bench::alternating(args = (10usize), setup = setup_native_2421c138264efded)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2421c138264efded)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2421c138264efded)]
    fn native_2421c138264efded(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2421c138264efded"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2421c138264efded(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2421C138264EFDED,
        GROUP_NAME,
        "count_rust_api_2421c138264efded"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2421c138264efded)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2421c138264efded)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2421c138264efded)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2421c138264efded)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2421c138264efded)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2421c138264efded)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2421c138264efded)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2421c138264efded)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2421c138264efded)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2421c138264efded)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2421c138264efded)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2421c138264efded)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2421c138264efded)]
    fn reference_2421c138264efded(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2421c138264efded"
        );
        std::hint::black_box(result)
    }
    fn setup_native_69c7af2a5a98caf8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_69C7AF2A5A98CAF8,
        GROUP_NAME,
        "count_rust_windows_x86_64_69c7af2a5a98caf8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_69c7af2a5a98caf8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_69c7af2a5a98caf8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_69c7af2a5a98caf8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_69c7af2a5a98caf8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_69c7af2a5a98caf8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_69c7af2a5a98caf8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_69c7af2a5a98caf8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_69c7af2a5a98caf8)]
    #[bench::space_run(args = (8usize), setup = setup_native_69c7af2a5a98caf8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_69c7af2a5a98caf8)]
    #[bench::alternating(args = (10usize), setup = setup_native_69c7af2a5a98caf8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_69c7af2a5a98caf8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_69c7af2a5a98caf8)]
    fn native_69c7af2a5a98caf8(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_69c7af2a5a98caf8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_69c7af2a5a98caf8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_69C7AF2A5A98CAF8,
        GROUP_NAME,
        "count_rust_windows_x86_64_69c7af2a5a98caf8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_69c7af2a5a98caf8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_69c7af2a5a98caf8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_69c7af2a5a98caf8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_69c7af2a5a98caf8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_69c7af2a5a98caf8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_69c7af2a5a98caf8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_69c7af2a5a98caf8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_69c7af2a5a98caf8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_69c7af2a5a98caf8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_69c7af2a5a98caf8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_69c7af2a5a98caf8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_69c7af2a5a98caf8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_69c7af2a5a98caf8)]
    fn reference_69c7af2a5a98caf8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_69c7af2a5a98caf8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4fd95676f51c98f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4FD95676F51C98F5,
        GROUP_NAME,
        "count_rust_bgzip_b_4fd95676f51c98f5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4fd95676f51c98f5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4fd95676f51c98f5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4fd95676f51c98f5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4fd95676f51c98f5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4fd95676f51c98f5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4fd95676f51c98f5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4fd95676f51c98f5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4fd95676f51c98f5)]
    #[bench::space_run(args = (8usize), setup = setup_native_4fd95676f51c98f5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4fd95676f51c98f5)]
    #[bench::alternating(args = (10usize), setup = setup_native_4fd95676f51c98f5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4fd95676f51c98f5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4fd95676f51c98f5)]
    fn native_4fd95676f51c98f5(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4fd95676f51c98f5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4fd95676f51c98f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4FD95676F51C98F5,
        GROUP_NAME,
        "count_rust_bgzip_b_4fd95676f51c98f5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4fd95676f51c98f5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4fd95676f51c98f5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4fd95676f51c98f5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4fd95676f51c98f5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4fd95676f51c98f5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4fd95676f51c98f5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4fd95676f51c98f5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4fd95676f51c98f5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4fd95676f51c98f5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4fd95676f51c98f5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4fd95676f51c98f5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4fd95676f51c98f5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4fd95676f51c98f5)]
    fn reference_4fd95676f51c98f5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4fd95676f51c98f5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_82565a710ccaff2a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_82565A710CCAFF2A,
        GROUP_NAME,
        "count_rust_bfind_b_82565a710ccaff2a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_82565a710ccaff2a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_82565a710ccaff2a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_82565a710ccaff2a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_82565a710ccaff2a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_82565a710ccaff2a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_82565a710ccaff2a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_82565a710ccaff2a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_82565a710ccaff2a)]
    #[bench::space_run(args = (8usize), setup = setup_native_82565a710ccaff2a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_82565a710ccaff2a)]
    #[bench::alternating(args = (10usize), setup = setup_native_82565a710ccaff2a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_82565a710ccaff2a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_82565a710ccaff2a)]
    fn native_82565a710ccaff2a(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_82565a710ccaff2a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_82565a710ccaff2a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_82565A710CCAFF2A,
        GROUP_NAME,
        "count_rust_bfind_b_82565a710ccaff2a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_82565a710ccaff2a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_82565a710ccaff2a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_82565a710ccaff2a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_82565a710ccaff2a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_82565a710ccaff2a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_82565a710ccaff2a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_82565a710ccaff2a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_82565a710ccaff2a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_82565a710ccaff2a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_82565a710ccaff2a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_82565a710ccaff2a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_82565a710ccaff2a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_82565a710ccaff2a)]
    fn reference_82565a710ccaff2a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_82565a710ccaff2a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d3deef0ec9a53555(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D3DEEF0EC9A53555,
        GROUP_NAME,
        "count_rust_bnode_b_d3deef0ec9a53555"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d3deef0ec9a53555)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d3deef0ec9a53555)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d3deef0ec9a53555)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d3deef0ec9a53555)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d3deef0ec9a53555)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d3deef0ec9a53555)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d3deef0ec9a53555)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d3deef0ec9a53555)]
    #[bench::space_run(args = (8usize), setup = setup_native_d3deef0ec9a53555)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d3deef0ec9a53555)]
    #[bench::alternating(args = (10usize), setup = setup_native_d3deef0ec9a53555)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d3deef0ec9a53555)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d3deef0ec9a53555)]
    fn native_d3deef0ec9a53555(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d3deef0ec9a53555"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d3deef0ec9a53555(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D3DEEF0EC9A53555,
        GROUP_NAME,
        "count_rust_bnode_b_d3deef0ec9a53555"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d3deef0ec9a53555)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d3deef0ec9a53555)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d3deef0ec9a53555)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d3deef0ec9a53555)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d3deef0ec9a53555)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d3deef0ec9a53555)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d3deef0ec9a53555)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d3deef0ec9a53555)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d3deef0ec9a53555)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d3deef0ec9a53555)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d3deef0ec9a53555)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d3deef0ec9a53555)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d3deef0ec9a53555)]
    fn reference_d3deef0ec9a53555(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d3deef0ec9a53555"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d9ee975fcfaa31f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D9EE975FCFAA31F8,
        GROUP_NAME,
        "count_rust_bshipped_b_d9ee975fcfaa31f8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d9ee975fcfaa31f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d9ee975fcfaa31f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d9ee975fcfaa31f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d9ee975fcfaa31f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d9ee975fcfaa31f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d9ee975fcfaa31f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d9ee975fcfaa31f8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d9ee975fcfaa31f8)]
    #[bench::space_run(args = (8usize), setup = setup_native_d9ee975fcfaa31f8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d9ee975fcfaa31f8)]
    #[bench::alternating(args = (10usize), setup = setup_native_d9ee975fcfaa31f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d9ee975fcfaa31f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d9ee975fcfaa31f8)]
    fn native_d9ee975fcfaa31f8(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d9ee975fcfaa31f8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d9ee975fcfaa31f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D9EE975FCFAA31F8,
        GROUP_NAME,
        "count_rust_bshipped_b_d9ee975fcfaa31f8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d9ee975fcfaa31f8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d9ee975fcfaa31f8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d9ee975fcfaa31f8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d9ee975fcfaa31f8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d9ee975fcfaa31f8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d9ee975fcfaa31f8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d9ee975fcfaa31f8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d9ee975fcfaa31f8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d9ee975fcfaa31f8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d9ee975fcfaa31f8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d9ee975fcfaa31f8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d9ee975fcfaa31f8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d9ee975fcfaa31f8)]
    fn reference_d9ee975fcfaa31f8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d9ee975fcfaa31f8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e2ad9dae6cc8023b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E2AD9DAE6CC8023B,
        GROUP_NAME,
        "count_rust_bwip_b_e2ad9dae6cc8023b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e2ad9dae6cc8023b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e2ad9dae6cc8023b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e2ad9dae6cc8023b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e2ad9dae6cc8023b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e2ad9dae6cc8023b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e2ad9dae6cc8023b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e2ad9dae6cc8023b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e2ad9dae6cc8023b)]
    #[bench::space_run(args = (8usize), setup = setup_native_e2ad9dae6cc8023b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e2ad9dae6cc8023b)]
    #[bench::alternating(args = (10usize), setup = setup_native_e2ad9dae6cc8023b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e2ad9dae6cc8023b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e2ad9dae6cc8023b)]
    fn native_e2ad9dae6cc8023b(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e2ad9dae6cc8023b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e2ad9dae6cc8023b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E2AD9DAE6CC8023B,
        GROUP_NAME,
        "count_rust_bwip_b_e2ad9dae6cc8023b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e2ad9dae6cc8023b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e2ad9dae6cc8023b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e2ad9dae6cc8023b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e2ad9dae6cc8023b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e2ad9dae6cc8023b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e2ad9dae6cc8023b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e2ad9dae6cc8023b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e2ad9dae6cc8023b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e2ad9dae6cc8023b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e2ad9dae6cc8023b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e2ad9dae6cc8023b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e2ad9dae6cc8023b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e2ad9dae6cc8023b)]
    fn reference_e2ad9dae6cc8023b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e2ad9dae6cc8023b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_95491c80fac30438(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_95491C80FAC30438,
        GROUP_NAME,
        "count_rust_pattern_95491c80fac30438"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_95491c80fac30438)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_95491c80fac30438)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_95491c80fac30438)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_95491c80fac30438)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_95491c80fac30438)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_95491c80fac30438)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_95491c80fac30438)]
    #[bench::zero_run(args = (7usize), setup = setup_native_95491c80fac30438)]
    #[bench::space_run(args = (8usize), setup = setup_native_95491c80fac30438)]
    #[bench::newline_run(args = (9usize), setup = setup_native_95491c80fac30438)]
    #[bench::alternating(args = (10usize), setup = setup_native_95491c80fac30438)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_95491c80fac30438)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_95491c80fac30438)]
    fn native_95491c80fac30438(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_95491c80fac30438"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_95491c80fac30438(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_95491C80FAC30438,
        GROUP_NAME,
        "count_rust_pattern_95491c80fac30438"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_95491c80fac30438)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_95491c80fac30438)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_95491c80fac30438)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_95491c80fac30438)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_95491c80fac30438)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_95491c80fac30438)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_95491c80fac30438)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_95491c80fac30438)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_95491c80fac30438)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_95491c80fac30438)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_95491c80fac30438)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_95491c80fac30438)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_95491c80fac30438)]
    fn reference_95491c80fac30438(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_95491c80fac30438"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b1e8741a09078a02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B1E8741A09078A02,
        GROUP_NAME,
        "count_rust_pattern_b1e8741a09078a02"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b1e8741a09078a02)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b1e8741a09078a02)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b1e8741a09078a02)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b1e8741a09078a02)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b1e8741a09078a02)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b1e8741a09078a02)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b1e8741a09078a02)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b1e8741a09078a02)]
    #[bench::space_run(args = (8usize), setup = setup_native_b1e8741a09078a02)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b1e8741a09078a02)]
    #[bench::alternating(args = (10usize), setup = setup_native_b1e8741a09078a02)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b1e8741a09078a02)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b1e8741a09078a02)]
    fn native_b1e8741a09078a02(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b1e8741a09078a02"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b1e8741a09078a02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B1E8741A09078A02,
        GROUP_NAME,
        "count_rust_pattern_b1e8741a09078a02"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b1e8741a09078a02)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b1e8741a09078a02)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b1e8741a09078a02)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b1e8741a09078a02)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b1e8741a09078a02)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b1e8741a09078a02)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b1e8741a09078a02)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b1e8741a09078a02)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b1e8741a09078a02)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b1e8741a09078a02)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b1e8741a09078a02)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b1e8741a09078a02)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b1e8741a09078a02)]
    fn reference_b1e8741a09078a02(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b1e8741a09078a02"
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
                criterion::BenchmarkId::new(NATIVE_0956F007B5E3FCDF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0956f007b5e3fcdf(regime);
                    bencher.iter(|| native_0956f007b5e3fcdf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0956F007B5E3FCDF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0956f007b5e3fcdf(regime);
                    bencher.iter(|| reference_0956f007b5e3fcdf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2EDABEA351624CE0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2edabea351624ce0(regime);
                    bencher.iter(|| native_2edabea351624ce0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2EDABEA351624CE0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2edabea351624ce0(regime);
                    bencher.iter(|| reference_2edabea351624ce0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_76E4BCAA46B6BA09.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_76e4bcaa46b6ba09(regime);
                    bencher.iter(|| native_76e4bcaa46b6ba09(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_76E4BCAA46B6BA09.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_76e4bcaa46b6ba09(regime);
                    bencher.iter(|| reference_76e4bcaa46b6ba09(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B23C7F503295CFCC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b23c7f503295cfcc(regime);
                    bencher.iter(|| native_b23c7f503295cfcc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B23C7F503295CFCC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b23c7f503295cfcc(regime);
                    bencher.iter(|| reference_b23c7f503295cfcc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B42840878901E20A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b42840878901e20a(regime);
                    bencher.iter(|| native_b42840878901e20a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B42840878901E20A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b42840878901e20a(regime);
                    bencher.iter(|| reference_b42840878901e20a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BA5C2061888EE3C5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ba5c2061888ee3c5(regime);
                    bencher.iter(|| native_ba5c2061888ee3c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BA5C2061888EE3C5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ba5c2061888ee3c5(regime);
                    bencher.iter(|| reference_ba5c2061888ee3c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C1E39FBBFEDE6D25.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c1e39fbbfede6d25(regime);
                    bencher.iter(|| native_c1e39fbbfede6d25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C1E39FBBFEDE6D25.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c1e39fbbfede6d25(regime);
                    bencher.iter(|| reference_c1e39fbbfede6d25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C375811A130926B4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c375811a130926b4(regime);
                    bencher.iter(|| native_c375811a130926b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C375811A130926B4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c375811a130926b4(regime);
                    bencher.iter(|| reference_c375811a130926b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FED4E91EFC5F667B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fed4e91efc5f667b(regime);
                    bencher.iter(|| native_fed4e91efc5f667b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FED4E91EFC5F667B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fed4e91efc5f667b(regime);
                    bencher.iter(|| reference_fed4e91efc5f667b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2421C138264EFDED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2421c138264efded(regime);
                    bencher.iter(|| native_2421c138264efded(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2421C138264EFDED.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2421c138264efded(regime);
                    bencher.iter(|| reference_2421c138264efded(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_69C7AF2A5A98CAF8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_69c7af2a5a98caf8(regime);
                    bencher.iter(|| native_69c7af2a5a98caf8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_69C7AF2A5A98CAF8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_69c7af2a5a98caf8(regime);
                    bencher.iter(|| reference_69c7af2a5a98caf8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4FD95676F51C98F5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4fd95676f51c98f5(regime);
                    bencher.iter(|| native_4fd95676f51c98f5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4FD95676F51C98F5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4fd95676f51c98f5(regime);
                    bencher.iter(|| reference_4fd95676f51c98f5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_82565A710CCAFF2A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_82565a710ccaff2a(regime);
                    bencher.iter(|| native_82565a710ccaff2a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_82565A710CCAFF2A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_82565a710ccaff2a(regime);
                    bencher.iter(|| reference_82565a710ccaff2a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D3DEEF0EC9A53555.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d3deef0ec9a53555(regime);
                    bencher.iter(|| native_d3deef0ec9a53555(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D3DEEF0EC9A53555.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d3deef0ec9a53555(regime);
                    bencher.iter(|| reference_d3deef0ec9a53555(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D9EE975FCFAA31F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d9ee975fcfaa31f8(regime);
                    bencher.iter(|| native_d9ee975fcfaa31f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D9EE975FCFAA31F8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d9ee975fcfaa31f8(regime);
                    bencher.iter(|| reference_d9ee975fcfaa31f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E2AD9DAE6CC8023B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e2ad9dae6cc8023b(regime);
                    bencher.iter(|| native_e2ad9dae6cc8023b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E2AD9DAE6CC8023B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e2ad9dae6cc8023b(regime);
                    bencher.iter(|| reference_e2ad9dae6cc8023b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_95491C80FAC30438.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_95491c80fac30438(regime);
                    bencher.iter(|| native_95491c80fac30438(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_95491C80FAC30438.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_95491c80fac30438(regime);
                    bencher.iter(|| reference_95491c80fac30438(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B1E8741A09078A02.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b1e8741a09078a02(regime);
                    bencher.iter(|| native_b1e8741a09078a02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B1E8741A09078A02.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b1e8741a09078a02(regime);
                    bencher.iter(|| reference_b1e8741a09078a02(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_0956F007B5E3FCDF , REFERENCE_0956F007B5E3FCDF , NATIVE_2EDABEA351624CE0 , REFERENCE_2EDABEA351624CE0 , NATIVE_76E4BCAA46B6BA09 , REFERENCE_76E4BCAA46B6BA09 , NATIVE_B23C7F503295CFCC , REFERENCE_B23C7F503295CFCC , NATIVE_B42840878901E20A , REFERENCE_B42840878901E20A , NATIVE_BA5C2061888EE3C5 , REFERENCE_BA5C2061888EE3C5 , NATIVE_C1E39FBBFEDE6D25 , REFERENCE_C1E39FBBFEDE6D25 , NATIVE_C375811A130926B4 , REFERENCE_C375811A130926B4 , NATIVE_FED4E91EFC5F667B , REFERENCE_FED4E91EFC5F667B , NATIVE_2421C138264EFDED , REFERENCE_2421C138264EFDED , NATIVE_69C7AF2A5A98CAF8 , REFERENCE_69C7AF2A5A98CAF8 , NATIVE_4FD95676F51C98F5 , REFERENCE_4FD95676F51C98F5 , NATIVE_82565A710CCAFF2A , REFERENCE_82565A710CCAFF2A , NATIVE_D3DEEF0EC9A53555 , REFERENCE_D3DEEF0EC9A53555 , NATIVE_D9EE975FCFAA31F8 , REFERENCE_D9EE975FCFAA31F8 , NATIVE_E2AD9DAE6CC8023B , REFERENCE_E2AD9DAE6CC8023B , NATIVE_95491C80FAC30438 , REFERENCE_95491C80FAC30438 , NATIVE_B1E8741A09078A02 , REFERENCE_B1E8741A09078A02] , } , } ,);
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
