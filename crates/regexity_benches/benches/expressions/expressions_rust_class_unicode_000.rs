//! Count workloads for related rust expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_rust_class_unicode_000";
regexity::regex!(
    Native0,
    "([\\x{4E00}-\\x{9FFF}\\x{3400}-\\x{4DBF}\\x{20000}-\\x{2A6DF}\\x{2A700}-\\x{2B73F}\\x{2B740}-\\x{2B81F}\\x{2B920}-\\x{2CEAF}\\x{F900}-\\x{FAFF}\\x{2F800}-\\x{2FA1F}])",
    dialect = Rust
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Native1, "([^_])_([a-z])", dialect = Rust);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Native2, "(\\d),(\\d)", dialect = Rust);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Native3, "([^0-9])%", dialect = Rust);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Native4, "(?i)installed", dialect = Rust);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Native5, "[.$¢€£]([^0-9])", dialect = Rust);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Native6, "\\s;", dialect = Rust);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Native7, "https://downloads.haskell.org", dialect = Rust);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Native8, "[⬇⏳⌛⏬🔽📥☁]", dialect = Rust);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Native9, "(?i)[^#a-f\\d]", dialect = Rust);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Native10, "[^\\p{L}\\p{M}\\p{N}\\p{Pc}\\- ]", dialect = Rust);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Native11,
    "\\x{202d}|\\x{202e}|\\x{206a}|\\x{206b}|\\x{206c}|\\x{206d}|\\x{206e}|\\x{feff}",
    dialect = Rust
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Native12,
    "[/^*!?$&(){}\\[\\]+=~`\\s|@,'\"><:;]",
    dialect = Rust
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Native13, "[^\\w\\s']", dialect = Rust);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
static ENTRIES: [support::Entry; 14usize] = [
    support::Entry {
        local: 0usize,
        index: 2456usize,
        id: "579f38f9da7337c2",
        pattern: "([\\x{4E00}-\\x{9FFF}\\x{3400}-\\x{4DBF}\\x{20000}-\\x{2A6DF}\\x{2A700}-\\x{2B73F}\\x{2B740}-\\x{2B81F}\\x{2B920}-\\x{2CEAF}\\x{F900}-\\x{FAFF}\\x{2F800}-\\x{2FA1F}])",
        engine: "Rust regex",
        url: "https://github.com/Systemcluster/kitoken/blob/11b655924c8e2a5d51fa3dc6d374bf75d2eada29/src/convert/tokenizers.rs#L504",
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
        index: 2531usize,
        id: "d018ab9f96ebcfeb",
        pattern: "([^_])_([a-z])",
        engine: "Rust regex",
        url: "https://github.com/denoland/deno_lint/blob/2dd8ec6b3796d4ae3a455456fa63b22f123e5cab/src/rules/camelcase.rs#L54",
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
        index: 14766usize,
        id: "90c959cc32314165",
        pattern: "(\\d),(\\d)",
        engine: "Rust regex",
        url: "https://github.com/akmathur1/Kiku-/blob/cd500ae0f50757d97935d37cc0a43f12261dffc6/src/normalize.rs#L718",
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
        index: 14769usize,
        id: "d51e0cd398bf0709",
        pattern: "([^0-9])%",
        engine: "Rust regex",
        url: "https://github.com/akmathur1/Kiku-/blob/cd500ae0f50757d97935d37cc0a43f12261dffc6/src/normalize.rs#L721",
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
        index: 14728usize,
        id: "955aaae6b2caa2cc",
        pattern: "(?i)installed",
        engine: "Rust regex",
        url: "https://github.com/webosbrew/ares-cli-rs/blob/bb5ce08e8d7ae2dd9a136f521f0a73cd81e4acee/ares-install/src/install.rs#L264",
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
        index: 14768usize,
        id: "7ae2d9be104c4e45",
        pattern: "[.$¢€£]([^0-9])",
        engine: "Rust regex",
        url: "https://github.com/akmathur1/Kiku-/blob/cd500ae0f50757d97935d37cc0a43f12261dffc6/src/normalize.rs#L720",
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
        index: 14152usize,
        id: "b1eee71a090cb919",
        pattern: "\\s;",
        engine: "Rust regex",
        url: "https://github.com/rust-lang/rust/blob/6bb812b714cce8e08864b7b569303f25ab08eaad/src/tools/rustfmt/src/items.rs#L3609",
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
        index: 14725usize,
        id: "822ccd7dd9453ce9",
        pattern: "https://downloads.haskell.org",
        engine: "Rust regex",
        url: "https://github.com/sjtug/mirror-clone/blob/40b3a95545d2b17641748cc0a670660b7b710996/src/main.rs#L123",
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
        index: 14494usize,
        id: "01668d054a9ec8a8",
        pattern: "[⬇⏳⌛⏬🔽📥☁]",
        engine: "Rust regex",
        url: "https://github.com/harborstremio/harbor/blob/0117755855d3f43960bad3f9f62b69ef851d5991/harbor-core/src/trust.rs#L71",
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
        index: 1487usize,
        id: "0db3d4fd06c5133b",
        pattern: "(?i)[^#a-f\\d]",
        engine: "Rust regex",
        url: "https://github.com/raphamorim/rio/blob/9f03e682abac2bd17504bed0973dd1801310d3c4/rio-vt/src/config/colors/mod.rs#L519",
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
        index: 14810usize,
        id: "1a50bad303f09798",
        pattern: "[^\\p{L}\\p{M}\\p{N}\\p{Pc}\\- ]",
        engine: "Rust regex",
        url: "https://github.com/yceffort/rust-markdownlint/blob/94823412f7376466e46bf6a6ecc4ec275c5895ab/crates/core/src/rules/md051.rs#L35",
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
        index: 8425usize,
        id: "6439881305430cf2",
        pattern: "\\x{202d}|\\x{202e}|\\x{206a}|\\x{206b}|\\x{206c}|\\x{206d}|\\x{206e}|\\x{feff}",
        engine: "Rust regex",
        url: "https://github.com/facebook/sapling/blob/ec5a6d75a0f6cccccdeeb78195281fcc4b532f93/eden/mononoke/features/hooks/src/implementations/no_insecure_filenames.rs#L47",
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
        index: 14492usize,
        id: "7ee0ed82e7335660",
        pattern: "[/^*!?$&(){}\\[\\]+=~`\\s|@,'\"><:;]",
        engine: "Rust regex",
        url: "https://github.com/brave/adblock-rust/blob/2b7ebab7bd59c4d1a470adb5a6624b35a7d8236a/src/filters/network.rs#L922",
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
        index: 14635usize,
        id: "f8889ab264f4e010",
        pattern: "[^\\w\\s']",
        engine: "Rust regex",
        url: "https://github.com/twofolp/tucus-playes/blob/4229fa7b53a7f648418adc5487c7344326345de6/src-tauri/src/lib.rs#L1026",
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
];
mod measurements {
    use super::*;
    fn setup_native_579f38f9da7337c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_579F38F9DA7337C2,
        GROUP_NAME,
        "count_rust_x_4e00_x_9fff_579f38f9da7337c2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_579f38f9da7337c2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_579f38f9da7337c2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_579f38f9da7337c2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_579f38f9da7337c2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_579f38f9da7337c2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_579f38f9da7337c2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_579f38f9da7337c2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_579f38f9da7337c2)]
    #[bench::space_run(args = (8usize), setup = setup_native_579f38f9da7337c2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_579f38f9da7337c2)]
    #[bench::alternating(args = (10usize), setup = setup_native_579f38f9da7337c2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_579f38f9da7337c2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_579f38f9da7337c2)]
    fn native_579f38f9da7337c2(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_579f38f9da7337c2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_579f38f9da7337c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_579F38F9DA7337C2,
        GROUP_NAME,
        "count_rust_x_4e00_x_9fff_579f38f9da7337c2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_579f38f9da7337c2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_579f38f9da7337c2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_579f38f9da7337c2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_579f38f9da7337c2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_579f38f9da7337c2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_579f38f9da7337c2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_579f38f9da7337c2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_579f38f9da7337c2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_579f38f9da7337c2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_579f38f9da7337c2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_579f38f9da7337c2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_579f38f9da7337c2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_579f38f9da7337c2)]
    fn reference_579f38f9da7337c2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_579f38f9da7337c2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d018ab9f96ebcfeb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_D018AB9F96EBCFEB, GROUP_NAME, "count_rust_a_z_d018ab9f96ebcfeb")]
    #[bench::empty(args = (0usize), setup = setup_native_d018ab9f96ebcfeb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d018ab9f96ebcfeb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d018ab9f96ebcfeb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d018ab9f96ebcfeb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d018ab9f96ebcfeb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d018ab9f96ebcfeb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d018ab9f96ebcfeb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d018ab9f96ebcfeb)]
    #[bench::space_run(args = (8usize), setup = setup_native_d018ab9f96ebcfeb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d018ab9f96ebcfeb)]
    #[bench::alternating(args = (10usize), setup = setup_native_d018ab9f96ebcfeb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d018ab9f96ebcfeb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d018ab9f96ebcfeb)]
    fn native_d018ab9f96ebcfeb(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d018ab9f96ebcfeb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d018ab9f96ebcfeb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D018AB9F96EBCFEB,
        GROUP_NAME,
        "count_rust_a_z_d018ab9f96ebcfeb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d018ab9f96ebcfeb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d018ab9f96ebcfeb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d018ab9f96ebcfeb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d018ab9f96ebcfeb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d018ab9f96ebcfeb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d018ab9f96ebcfeb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d018ab9f96ebcfeb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d018ab9f96ebcfeb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d018ab9f96ebcfeb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d018ab9f96ebcfeb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d018ab9f96ebcfeb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d018ab9f96ebcfeb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d018ab9f96ebcfeb)]
    fn reference_d018ab9f96ebcfeb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d018ab9f96ebcfeb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_90c959cc32314165(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_90C959CC32314165, GROUP_NAME, "count_rust_d_d_90c959cc32314165")]
    #[bench::empty(args = (0usize), setup = setup_native_90c959cc32314165)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_90c959cc32314165)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_90c959cc32314165)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_90c959cc32314165)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_90c959cc32314165)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_90c959cc32314165)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_90c959cc32314165)]
    #[bench::zero_run(args = (7usize), setup = setup_native_90c959cc32314165)]
    #[bench::space_run(args = (8usize), setup = setup_native_90c959cc32314165)]
    #[bench::newline_run(args = (9usize), setup = setup_native_90c959cc32314165)]
    #[bench::alternating(args = (10usize), setup = setup_native_90c959cc32314165)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_90c959cc32314165)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_90c959cc32314165)]
    fn native_90c959cc32314165(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_90c959cc32314165"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_90c959cc32314165(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_90C959CC32314165,
        GROUP_NAME,
        "count_rust_d_d_90c959cc32314165"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_90c959cc32314165)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_90c959cc32314165)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_90c959cc32314165)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_90c959cc32314165)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_90c959cc32314165)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_90c959cc32314165)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_90c959cc32314165)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_90c959cc32314165)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_90c959cc32314165)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_90c959cc32314165)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_90c959cc32314165)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_90c959cc32314165)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_90c959cc32314165)]
    fn reference_90c959cc32314165(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_90c959cc32314165"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d51e0cd398bf0709(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_D51E0CD398BF0709, GROUP_NAME, "count_rust_0_9_d51e0cd398bf0709")]
    #[bench::empty(args = (0usize), setup = setup_native_d51e0cd398bf0709)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d51e0cd398bf0709)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d51e0cd398bf0709)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d51e0cd398bf0709)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d51e0cd398bf0709)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d51e0cd398bf0709)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d51e0cd398bf0709)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d51e0cd398bf0709)]
    #[bench::space_run(args = (8usize), setup = setup_native_d51e0cd398bf0709)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d51e0cd398bf0709)]
    #[bench::alternating(args = (10usize), setup = setup_native_d51e0cd398bf0709)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d51e0cd398bf0709)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d51e0cd398bf0709)]
    fn native_d51e0cd398bf0709(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d51e0cd398bf0709"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d51e0cd398bf0709(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D51E0CD398BF0709,
        GROUP_NAME,
        "count_rust_0_9_d51e0cd398bf0709"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d51e0cd398bf0709)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d51e0cd398bf0709)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d51e0cd398bf0709)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d51e0cd398bf0709)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d51e0cd398bf0709)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d51e0cd398bf0709)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d51e0cd398bf0709)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d51e0cd398bf0709)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d51e0cd398bf0709)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d51e0cd398bf0709)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d51e0cd398bf0709)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d51e0cd398bf0709)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d51e0cd398bf0709)]
    fn reference_d51e0cd398bf0709(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d51e0cd398bf0709"
        );
        std::hint::black_box(result)
    }
    fn setup_native_955aaae6b2caa2cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_955AAAE6B2CAA2CC,
        GROUP_NAME,
        "count_rust_i_installed_955aaae6b2caa2cc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_955aaae6b2caa2cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_955aaae6b2caa2cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_955aaae6b2caa2cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_955aaae6b2caa2cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_955aaae6b2caa2cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_955aaae6b2caa2cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_955aaae6b2caa2cc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_955aaae6b2caa2cc)]
    #[bench::space_run(args = (8usize), setup = setup_native_955aaae6b2caa2cc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_955aaae6b2caa2cc)]
    #[bench::alternating(args = (10usize), setup = setup_native_955aaae6b2caa2cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_955aaae6b2caa2cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_955aaae6b2caa2cc)]
    fn native_955aaae6b2caa2cc(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_955aaae6b2caa2cc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_955aaae6b2caa2cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_955AAAE6B2CAA2CC,
        GROUP_NAME,
        "count_rust_i_installed_955aaae6b2caa2cc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_955aaae6b2caa2cc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_955aaae6b2caa2cc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_955aaae6b2caa2cc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_955aaae6b2caa2cc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_955aaae6b2caa2cc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_955aaae6b2caa2cc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_955aaae6b2caa2cc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_955aaae6b2caa2cc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_955aaae6b2caa2cc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_955aaae6b2caa2cc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_955aaae6b2caa2cc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_955aaae6b2caa2cc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_955aaae6b2caa2cc)]
    fn reference_955aaae6b2caa2cc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_955aaae6b2caa2cc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7ae2d9be104c4e45(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_7AE2D9BE104C4E45, GROUP_NAME, "count_rust_0_9_7ae2d9be104c4e45")]
    #[bench::empty(args = (0usize), setup = setup_native_7ae2d9be104c4e45)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7ae2d9be104c4e45)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7ae2d9be104c4e45)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7ae2d9be104c4e45)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7ae2d9be104c4e45)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7ae2d9be104c4e45)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7ae2d9be104c4e45)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7ae2d9be104c4e45)]
    #[bench::space_run(args = (8usize), setup = setup_native_7ae2d9be104c4e45)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7ae2d9be104c4e45)]
    #[bench::alternating(args = (10usize), setup = setup_native_7ae2d9be104c4e45)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7ae2d9be104c4e45)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7ae2d9be104c4e45)]
    fn native_7ae2d9be104c4e45(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7ae2d9be104c4e45"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7ae2d9be104c4e45(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7AE2D9BE104C4E45,
        GROUP_NAME,
        "count_rust_0_9_7ae2d9be104c4e45"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7ae2d9be104c4e45)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7ae2d9be104c4e45)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7ae2d9be104c4e45)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7ae2d9be104c4e45)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7ae2d9be104c4e45)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7ae2d9be104c4e45)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7ae2d9be104c4e45)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7ae2d9be104c4e45)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7ae2d9be104c4e45)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7ae2d9be104c4e45)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7ae2d9be104c4e45)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7ae2d9be104c4e45)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7ae2d9be104c4e45)]
    fn reference_7ae2d9be104c4e45(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7ae2d9be104c4e45"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b1eee71a090cb919(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_B1EEE71A090CB919, GROUP_NAME, "count_rust_s_b1eee71a090cb919")]
    #[bench::empty(args = (0usize), setup = setup_native_b1eee71a090cb919)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b1eee71a090cb919)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b1eee71a090cb919)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b1eee71a090cb919)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b1eee71a090cb919)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b1eee71a090cb919)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b1eee71a090cb919)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b1eee71a090cb919)]
    #[bench::space_run(args = (8usize), setup = setup_native_b1eee71a090cb919)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b1eee71a090cb919)]
    #[bench::alternating(args = (10usize), setup = setup_native_b1eee71a090cb919)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b1eee71a090cb919)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b1eee71a090cb919)]
    fn native_b1eee71a090cb919(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b1eee71a090cb919"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b1eee71a090cb919(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B1EEE71A090CB919,
        GROUP_NAME,
        "count_rust_s_b1eee71a090cb919"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b1eee71a090cb919)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b1eee71a090cb919)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b1eee71a090cb919)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b1eee71a090cb919)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b1eee71a090cb919)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b1eee71a090cb919)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b1eee71a090cb919)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b1eee71a090cb919)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b1eee71a090cb919)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b1eee71a090cb919)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b1eee71a090cb919)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b1eee71a090cb919)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b1eee71a090cb919)]
    fn reference_b1eee71a090cb919(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b1eee71a090cb919"
        );
        std::hint::black_box(result)
    }
    fn setup_native_822ccd7dd9453ce9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_822CCD7DD9453CE9,
        GROUP_NAME,
        "count_rust_https_downloads_haskell_org_822ccd7dd9453ce9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_822ccd7dd9453ce9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_822ccd7dd9453ce9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_822ccd7dd9453ce9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_822ccd7dd9453ce9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_822ccd7dd9453ce9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_822ccd7dd9453ce9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_822ccd7dd9453ce9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_822ccd7dd9453ce9)]
    #[bench::space_run(args = (8usize), setup = setup_native_822ccd7dd9453ce9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_822ccd7dd9453ce9)]
    #[bench::alternating(args = (10usize), setup = setup_native_822ccd7dd9453ce9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_822ccd7dd9453ce9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_822ccd7dd9453ce9)]
    fn native_822ccd7dd9453ce9(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_822ccd7dd9453ce9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_822ccd7dd9453ce9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_822CCD7DD9453CE9,
        GROUP_NAME,
        "count_rust_https_downloads_haskell_org_822ccd7dd9453ce9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_822ccd7dd9453ce9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_822ccd7dd9453ce9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_822ccd7dd9453ce9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_822ccd7dd9453ce9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_822ccd7dd9453ce9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_822ccd7dd9453ce9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_822ccd7dd9453ce9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_822ccd7dd9453ce9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_822ccd7dd9453ce9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_822ccd7dd9453ce9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_822ccd7dd9453ce9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_822ccd7dd9453ce9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_822ccd7dd9453ce9)]
    fn reference_822ccd7dd9453ce9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_822ccd7dd9453ce9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_01668d054a9ec8a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_01668D054A9EC8A8,
        GROUP_NAME,
        "count_rust_pattern_01668d054a9ec8a8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_01668d054a9ec8a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_01668d054a9ec8a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_01668d054a9ec8a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_01668d054a9ec8a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_01668d054a9ec8a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_01668d054a9ec8a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_01668d054a9ec8a8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_01668d054a9ec8a8)]
    #[bench::space_run(args = (8usize), setup = setup_native_01668d054a9ec8a8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_01668d054a9ec8a8)]
    #[bench::alternating(args = (10usize), setup = setup_native_01668d054a9ec8a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_01668d054a9ec8a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_01668d054a9ec8a8)]
    fn native_01668d054a9ec8a8(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_01668d054a9ec8a8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_01668d054a9ec8a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_01668D054A9EC8A8,
        GROUP_NAME,
        "count_rust_pattern_01668d054a9ec8a8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_01668d054a9ec8a8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_01668d054a9ec8a8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_01668d054a9ec8a8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_01668d054a9ec8a8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_01668d054a9ec8a8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_01668d054a9ec8a8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_01668d054a9ec8a8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_01668d054a9ec8a8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_01668d054a9ec8a8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_01668d054a9ec8a8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_01668d054a9ec8a8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_01668d054a9ec8a8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_01668d054a9ec8a8)]
    fn reference_01668d054a9ec8a8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_01668d054a9ec8a8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0db3d4fd06c5133b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0DB3D4FD06C5133B,
        GROUP_NAME,
        "count_rust_i_a_f_d_0db3d4fd06c5133b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0db3d4fd06c5133b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0db3d4fd06c5133b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0db3d4fd06c5133b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0db3d4fd06c5133b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0db3d4fd06c5133b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0db3d4fd06c5133b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0db3d4fd06c5133b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0db3d4fd06c5133b)]
    #[bench::space_run(args = (8usize), setup = setup_native_0db3d4fd06c5133b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0db3d4fd06c5133b)]
    #[bench::alternating(args = (10usize), setup = setup_native_0db3d4fd06c5133b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0db3d4fd06c5133b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0db3d4fd06c5133b)]
    fn native_0db3d4fd06c5133b(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0db3d4fd06c5133b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0db3d4fd06c5133b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0DB3D4FD06C5133B,
        GROUP_NAME,
        "count_rust_i_a_f_d_0db3d4fd06c5133b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0db3d4fd06c5133b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0db3d4fd06c5133b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0db3d4fd06c5133b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0db3d4fd06c5133b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0db3d4fd06c5133b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0db3d4fd06c5133b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0db3d4fd06c5133b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0db3d4fd06c5133b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0db3d4fd06c5133b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0db3d4fd06c5133b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0db3d4fd06c5133b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0db3d4fd06c5133b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0db3d4fd06c5133b)]
    fn reference_0db3d4fd06c5133b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0db3d4fd06c5133b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1a50bad303f09798(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1A50BAD303F09798,
        GROUP_NAME,
        "count_rust_p_l_p_m_1a50bad303f09798"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1a50bad303f09798)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1a50bad303f09798)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1a50bad303f09798)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1a50bad303f09798)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1a50bad303f09798)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1a50bad303f09798)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1a50bad303f09798)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1a50bad303f09798)]
    #[bench::space_run(args = (8usize), setup = setup_native_1a50bad303f09798)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1a50bad303f09798)]
    #[bench::alternating(args = (10usize), setup = setup_native_1a50bad303f09798)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1a50bad303f09798)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1a50bad303f09798)]
    fn native_1a50bad303f09798(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1a50bad303f09798"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1a50bad303f09798(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1A50BAD303F09798,
        GROUP_NAME,
        "count_rust_p_l_p_m_1a50bad303f09798"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1a50bad303f09798)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1a50bad303f09798)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1a50bad303f09798)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1a50bad303f09798)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1a50bad303f09798)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1a50bad303f09798)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1a50bad303f09798)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1a50bad303f09798)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1a50bad303f09798)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1a50bad303f09798)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1a50bad303f09798)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1a50bad303f09798)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1a50bad303f09798)]
    fn reference_1a50bad303f09798(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1a50bad303f09798"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6439881305430cf2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6439881305430CF2,
        GROUP_NAME,
        "count_rust_x_202d_x_202e_6439881305430cf2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6439881305430cf2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6439881305430cf2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6439881305430cf2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6439881305430cf2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6439881305430cf2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6439881305430cf2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6439881305430cf2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6439881305430cf2)]
    #[bench::space_run(args = (8usize), setup = setup_native_6439881305430cf2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6439881305430cf2)]
    #[bench::alternating(args = (10usize), setup = setup_native_6439881305430cf2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6439881305430cf2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6439881305430cf2)]
    fn native_6439881305430cf2(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6439881305430cf2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6439881305430cf2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6439881305430CF2,
        GROUP_NAME,
        "count_rust_x_202d_x_202e_6439881305430cf2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6439881305430cf2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6439881305430cf2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6439881305430cf2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6439881305430cf2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6439881305430cf2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6439881305430cf2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6439881305430cf2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6439881305430cf2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6439881305430cf2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6439881305430cf2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6439881305430cf2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6439881305430cf2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6439881305430cf2)]
    fn reference_6439881305430cf2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6439881305430cf2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7ee0ed82e7335660(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_7EE0ED82E7335660, GROUP_NAME, "count_rust_s_7ee0ed82e7335660")]
    #[bench::empty(args = (0usize), setup = setup_native_7ee0ed82e7335660)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7ee0ed82e7335660)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7ee0ed82e7335660)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7ee0ed82e7335660)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7ee0ed82e7335660)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7ee0ed82e7335660)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7ee0ed82e7335660)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7ee0ed82e7335660)]
    #[bench::space_run(args = (8usize), setup = setup_native_7ee0ed82e7335660)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7ee0ed82e7335660)]
    #[bench::alternating(args = (10usize), setup = setup_native_7ee0ed82e7335660)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7ee0ed82e7335660)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7ee0ed82e7335660)]
    fn native_7ee0ed82e7335660(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7ee0ed82e7335660"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7ee0ed82e7335660(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7EE0ED82E7335660,
        GROUP_NAME,
        "count_rust_s_7ee0ed82e7335660"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7ee0ed82e7335660)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7ee0ed82e7335660)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7ee0ed82e7335660)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7ee0ed82e7335660)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7ee0ed82e7335660)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7ee0ed82e7335660)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7ee0ed82e7335660)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7ee0ed82e7335660)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7ee0ed82e7335660)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7ee0ed82e7335660)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7ee0ed82e7335660)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7ee0ed82e7335660)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7ee0ed82e7335660)]
    fn reference_7ee0ed82e7335660(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7ee0ed82e7335660"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f8889ab264f4e010(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_F8889AB264F4E010, GROUP_NAME, "count_rust_w_s_f8889ab264f4e010")]
    #[bench::empty(args = (0usize), setup = setup_native_f8889ab264f4e010)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f8889ab264f4e010)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f8889ab264f4e010)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f8889ab264f4e010)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f8889ab264f4e010)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f8889ab264f4e010)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f8889ab264f4e010)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f8889ab264f4e010)]
    #[bench::space_run(args = (8usize), setup = setup_native_f8889ab264f4e010)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f8889ab264f4e010)]
    #[bench::alternating(args = (10usize), setup = setup_native_f8889ab264f4e010)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f8889ab264f4e010)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f8889ab264f4e010)]
    fn native_f8889ab264f4e010(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f8889ab264f4e010"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f8889ab264f4e010(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F8889AB264F4E010,
        GROUP_NAME,
        "count_rust_w_s_f8889ab264f4e010"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f8889ab264f4e010)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f8889ab264f4e010)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f8889ab264f4e010)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f8889ab264f4e010)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f8889ab264f4e010)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f8889ab264f4e010)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f8889ab264f4e010)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f8889ab264f4e010)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f8889ab264f4e010)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f8889ab264f4e010)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f8889ab264f4e010)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f8889ab264f4e010)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f8889ab264f4e010)]
    fn reference_f8889ab264f4e010(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f8889ab264f4e010"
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
                criterion::BenchmarkId::new(NATIVE_579F38F9DA7337C2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_579f38f9da7337c2(regime);
                    bencher.iter(|| native_579f38f9da7337c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_579F38F9DA7337C2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_579f38f9da7337c2(regime);
                    bencher.iter(|| reference_579f38f9da7337c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D018AB9F96EBCFEB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d018ab9f96ebcfeb(regime);
                    bencher.iter(|| native_d018ab9f96ebcfeb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D018AB9F96EBCFEB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d018ab9f96ebcfeb(regime);
                    bencher.iter(|| reference_d018ab9f96ebcfeb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_90C959CC32314165.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_90c959cc32314165(regime);
                    bencher.iter(|| native_90c959cc32314165(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_90C959CC32314165.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_90c959cc32314165(regime);
                    bencher.iter(|| reference_90c959cc32314165(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D51E0CD398BF0709.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d51e0cd398bf0709(regime);
                    bencher.iter(|| native_d51e0cd398bf0709(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D51E0CD398BF0709.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d51e0cd398bf0709(regime);
                    bencher.iter(|| reference_d51e0cd398bf0709(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_955AAAE6B2CAA2CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_955aaae6b2caa2cc(regime);
                    bencher.iter(|| native_955aaae6b2caa2cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_955AAAE6B2CAA2CC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_955aaae6b2caa2cc(regime);
                    bencher.iter(|| reference_955aaae6b2caa2cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7AE2D9BE104C4E45.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7ae2d9be104c4e45(regime);
                    bencher.iter(|| native_7ae2d9be104c4e45(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7AE2D9BE104C4E45.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7ae2d9be104c4e45(regime);
                    bencher.iter(|| reference_7ae2d9be104c4e45(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B1EEE71A090CB919.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b1eee71a090cb919(regime);
                    bencher.iter(|| native_b1eee71a090cb919(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B1EEE71A090CB919.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b1eee71a090cb919(regime);
                    bencher.iter(|| reference_b1eee71a090cb919(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_822CCD7DD9453CE9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_822ccd7dd9453ce9(regime);
                    bencher.iter(|| native_822ccd7dd9453ce9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_822CCD7DD9453CE9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_822ccd7dd9453ce9(regime);
                    bencher.iter(|| reference_822ccd7dd9453ce9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_01668D054A9EC8A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_01668d054a9ec8a8(regime);
                    bencher.iter(|| native_01668d054a9ec8a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_01668D054A9EC8A8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_01668d054a9ec8a8(regime);
                    bencher.iter(|| reference_01668d054a9ec8a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0DB3D4FD06C5133B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0db3d4fd06c5133b(regime);
                    bencher.iter(|| native_0db3d4fd06c5133b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0DB3D4FD06C5133B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0db3d4fd06c5133b(regime);
                    bencher.iter(|| reference_0db3d4fd06c5133b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1A50BAD303F09798.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1a50bad303f09798(regime);
                    bencher.iter(|| native_1a50bad303f09798(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1A50BAD303F09798.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1a50bad303f09798(regime);
                    bencher.iter(|| reference_1a50bad303f09798(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6439881305430CF2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6439881305430cf2(regime);
                    bencher.iter(|| native_6439881305430cf2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6439881305430CF2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6439881305430cf2(regime);
                    bencher.iter(|| reference_6439881305430cf2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7EE0ED82E7335660.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7ee0ed82e7335660(regime);
                    bencher.iter(|| native_7ee0ed82e7335660(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7EE0ED82E7335660.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7ee0ed82e7335660(regime);
                    bencher.iter(|| reference_7ee0ed82e7335660(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F8889AB264F4E010.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f8889ab264f4e010(regime);
                    bencher.iter(|| native_f8889ab264f4e010(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F8889AB264F4E010.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f8889ab264f4e010(regime);
                    bencher.iter(|| reference_f8889ab264f4e010(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_579F38F9DA7337C2 , REFERENCE_579F38F9DA7337C2 , NATIVE_D018AB9F96EBCFEB , REFERENCE_D018AB9F96EBCFEB , NATIVE_90C959CC32314165 , REFERENCE_90C959CC32314165 , NATIVE_D51E0CD398BF0709 , REFERENCE_D51E0CD398BF0709 , NATIVE_955AAAE6B2CAA2CC , REFERENCE_955AAAE6B2CAA2CC , NATIVE_7AE2D9BE104C4E45 , REFERENCE_7AE2D9BE104C4E45 , NATIVE_B1EEE71A090CB919 , REFERENCE_B1EEE71A090CB919 , NATIVE_822CCD7DD9453CE9 , REFERENCE_822CCD7DD9453CE9 , NATIVE_01668D054A9EC8A8 , REFERENCE_01668D054A9EC8A8 , NATIVE_0DB3D4FD06C5133B , REFERENCE_0DB3D4FD06C5133B , NATIVE_1A50BAD303F09798 , REFERENCE_1A50BAD303F09798 , NATIVE_6439881305430CF2 , REFERENCE_6439881305430CF2 , NATIVE_7EE0ED82E7335660 , REFERENCE_7EE0ED82E7335660 , NATIVE_F8889AB264F4E010 , REFERENCE_F8889AB264F4E010] , } , } ,);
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
