//! Count workloads for related rust expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_rust_nested_repeat_unicode_anchored_003";
regexity::regex!(
    Native0,
    ":\\d+(?::\\d+)?(?:[-–]\\d+(?::\\d+)?)?$",
    dialect = Rust
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Native1, "-\\d{4}-\\d{2}(-\\d{2})?$", dialect = Rust);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Native2, "\\.[cm]?js(\\?.*)?$", dialect = Rust);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Native3,
    "(?:^|[^0-9])((?:\\+?1[ .-]?)?(?:\\(\\s*[2-9][0-9]{2}\\s*\\)|[2-9][0-9]{2})[ .-]?[2-9][0-9]{2}[ .-]?[0-9]{4})\\b",
    dialect = Rust
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Native4,
    "(?i)(?:\\b|_)(?:musl|musllinux(?:[0-9_]+)?)(?:\\b|_)",
    dialect = Rust
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Native5,
    "(?i)(?:\\b|_)(?:linux|manylinux(?:[0-9_]+)?|musllinux(?:[0-9_]+)?|ubuntu|debian|fedora|centos|rhel|alpine|arch)(?:\\b|_|32|64|-)",
    dialect = Rust
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Native6,
    "(?i)(?:\\b|_)(?:darwin|mac(?:osx?)?|osx)(?:\\b|_)",
    dialect = Rust
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Native7,
    "(?i)(?:\\b|_)(?:android|linux|musllinux(?:[0-9_]+)?)(?:\\b|_)",
    dialect = Rust
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Native8,
    "(?mx)\n                    (\n                        # strip doctest PS1 prompt lines\n                        ^\\s*>>>\\s.*(\\n|$)\n                        |\n                        # strip doctest PS2 prompt lines\n                        # Also handles the case of an empty ... line.\n                        ^\\s*\\.\\.\\.((\\n|$)|\\s.*(\\n|$))\n                    )+\n                ",
    dialect = Rust
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Native9,
    "(?:\\+?1[-.\\s]?)?\\(?\\d{3}\\)?[-.\\s]?\\d{3}[-.\\s]?\\d{4}\\b|\\b\\d{3}[-.\\s]\\d{4}\\b|\\b\\d{10}\\b",
    dialect = Rust
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Native10,
    "(?i)(?:https?://|ftp://|www\\.)[^\\s]+|\\b(?:\\d{1,3}\\.){3}\\d{1,3}(?::\\d+)?(?:/[^\\s]*)?|\\b[A-Za-z0-9-]+\\.[A-Za-z]{2,}(?:/[^\\s]*)?",
    dialect = Rust
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
static ENTRIES: [support::Entry; 11usize] = [
    support::Entry {
        local: 0usize,
        index: 14466usize,
        id: "50b934b9a02bfb9e",
        pattern: ":\\d+(?::\\d+)?(?:[-–]\\d+(?::\\d+)?)?$",
        engine: "Rust regex",
        url: "https://github.com/openinterpreter/openinterpreter/blob/5b07159c477920c159d8892d112b480e7307f257/codex-rs/tui/src/markdown_render.rs#L371",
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
        index: 14897usize,
        id: "461825ecf54bb4b0",
        pattern: "-\\d{4}-\\d{2}(-\\d{2})?$",
        engine: "Rust regex",
        url: "https://github.com/tranphuc15122004/fast_infer_for_text_sum/blob/e0f4867a2ea35c52ba0c65df081a7ac1c182d67e/externals/SSSD/sgl-model-gateway/src/core/steps/worker/external/discover_models.rs#L29",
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
        index: 6688usize,
        id: "ca46029620d433d4",
        pattern: "\\.[cm]?js(\\?.*)?$",
        engine: "Rust regex",
        url: "https://github.com/web-infra-dev/rspack/blob/19f07b50cccabb05ec3eae47c79fb4d0a6889d11/crates/rspack_plugin_swc_js_minimizer/src/lib.rs#L47",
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
        index: 14586usize,
        id: "42ab73ad40358801",
        pattern: "(?:^|[^0-9])((?:\\+?1[ .-]?)?(?:\\(\\s*[2-9][0-9]{2}\\s*\\)|[2-9][0-9]{2})[ .-]?[2-9][0-9]{2}[ .-]?[0-9]{4})\\b",
        engine: "Rust regex",
        url: "https://github.com/Endle/beanbeaver-core/blob/9e5ec225c24611bb62ad28c8a8ba47ae05da3628/crates/receipt-core/src/merchant_details.rs#L47",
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
        index: 1439usize,
        id: "3398fddf1c110b1d",
        pattern: "(?i)(?:\\b|_)(?:musl|musllinux(?:[0-9_]+)?)(?:\\b|_)",
        engine: "Rust regex",
        url: "https://github.com/jdx/mise/blob/1b78447a2850cd245dcf1636ebd699fc09cdc989/src/backend/asset_matcher.rs#L188",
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
        index: 1436usize,
        id: "8a65c835bce76e55",
        pattern: "(?i)(?:\\b|_)(?:linux|manylinux(?:[0-9_]+)?|musllinux(?:[0-9_]+)?|ubuntu|debian|fedora|centos|rhel|alpine|arch)(?:\\b|_|32|64|-)",
        engine: "Rust regex",
        url: "https://github.com/jdx/mise/blob/1b78447a2850cd245dcf1636ebd699fc09cdc989/src/backend/asset_matcher.rs#L126",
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
        index: 1434usize,
        id: "03f837990a2d8636",
        pattern: "(?i)(?:\\b|_)(?:darwin|mac(?:osx?)?|osx)(?:\\b|_)",
        engine: "Rust regex",
        url: "https://github.com/jdx/mise/blob/1b78447a2850cd245dcf1636ebd699fc09cdc989/src/backend/asset_matcher.rs#L131",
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
        index: 1433usize,
        id: "103886b79424b8cd",
        pattern: "(?i)(?:\\b|_)(?:android|linux|musllinux(?:[0-9_]+)?)(?:\\b|_)",
        engine: "Rust regex",
        url: "https://github.com/jdx/mise/blob/1b78447a2850cd245dcf1636ebd699fc09cdc989/src/backend/asset_matcher.rs#L139",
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
        index: 14878usize,
        id: "c5e05f51ea2082da",
        pattern: "(?mx)\n                    (\n                        # strip doctest PS1 prompt lines\n                        ^\\s*>>>\\s.*(\\n|$)\n                        |\n                        # strip doctest PS2 prompt lines\n                        # Also handles the case of an empty ... line.\n                        ^\\s*\\.\\.\\.((\\n|$)|\\s.*(\\n|$))\n                    )+\n                ",
        engine: "Rust regex",
        url: "https://github.com/pexip/os-ruff/blob/0f2c8280925262924ac4ad72c3b4c25b120c965f/crates/ruff_python_formatter/tests/normalizer.rs#L219",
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
        index: 14129usize,
        id: "2e90e398aa8b2533",
        pattern: "(?:\\+?1[-.\\s]?)?\\(?\\d{3}\\)?[-.\\s]?\\d{3}[-.\\s]?\\d{4}\\b|\\b\\d{3}[-.\\s]\\d{4}\\b|\\b\\d{10}\\b",
        engine: "Rust regex",
        url: "https://github.com/memvid/memvid/blob/e6bd9f7b9c38cd8d5370fa0fc936ac1dcd751813/src/pii.rs#L97",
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
        index: 14816usize,
        id: "919661bd1d3ef544",
        pattern: "(?i)(?:https?://|ftp://|www\\.)[^\\s]+|\\b(?:\\d{1,3}\\.){3}\\d{1,3}(?::\\d+)?(?:/[^\\s]*)?|\\b[A-Za-z0-9-]+\\.[A-Za-z]{2,}(?:/[^\\s]*)?",
        engine: "Rust regex",
        url: "https://github.com/Revolab-Sdn-Bhd/revo-norm/blob/7842f290a19ba3e0f35e8a8de40aad510454604d/revonorm-core/src/entities.rs#L106",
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
    fn setup_native_50b934b9a02bfb9e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_50B934B9A02BFB9E,
        GROUP_NAME,
        "count_rust_d_d_d_d_50b934b9a02bfb9e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_50b934b9a02bfb9e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_50b934b9a02bfb9e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_50b934b9a02bfb9e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_50b934b9a02bfb9e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_50b934b9a02bfb9e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_50b934b9a02bfb9e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_50b934b9a02bfb9e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_50b934b9a02bfb9e)]
    #[bench::space_run(args = (8usize), setup = setup_native_50b934b9a02bfb9e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_50b934b9a02bfb9e)]
    #[bench::alternating(args = (10usize), setup = setup_native_50b934b9a02bfb9e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_50b934b9a02bfb9e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_50b934b9a02bfb9e)]
    fn native_50b934b9a02bfb9e(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_50b934b9a02bfb9e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_50b934b9a02bfb9e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_50B934B9A02BFB9E,
        GROUP_NAME,
        "count_rust_d_d_d_d_50b934b9a02bfb9e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_50b934b9a02bfb9e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_50b934b9a02bfb9e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_50b934b9a02bfb9e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_50b934b9a02bfb9e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_50b934b9a02bfb9e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_50b934b9a02bfb9e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_50b934b9a02bfb9e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_50b934b9a02bfb9e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_50b934b9a02bfb9e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_50b934b9a02bfb9e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_50b934b9a02bfb9e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_50b934b9a02bfb9e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_50b934b9a02bfb9e)]
    fn reference_50b934b9a02bfb9e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_50b934b9a02bfb9e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_461825ecf54bb4b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_461825ECF54BB4B0,
        GROUP_NAME,
        "count_rust_d_4_d_2_461825ecf54bb4b0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_461825ecf54bb4b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_461825ecf54bb4b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_461825ecf54bb4b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_461825ecf54bb4b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_461825ecf54bb4b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_461825ecf54bb4b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_461825ecf54bb4b0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_461825ecf54bb4b0)]
    #[bench::space_run(args = (8usize), setup = setup_native_461825ecf54bb4b0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_461825ecf54bb4b0)]
    #[bench::alternating(args = (10usize), setup = setup_native_461825ecf54bb4b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_461825ecf54bb4b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_461825ecf54bb4b0)]
    fn native_461825ecf54bb4b0(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_461825ecf54bb4b0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_461825ecf54bb4b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_461825ECF54BB4B0,
        GROUP_NAME,
        "count_rust_d_4_d_2_461825ecf54bb4b0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_461825ecf54bb4b0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_461825ecf54bb4b0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_461825ecf54bb4b0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_461825ecf54bb4b0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_461825ecf54bb4b0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_461825ecf54bb4b0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_461825ecf54bb4b0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_461825ecf54bb4b0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_461825ecf54bb4b0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_461825ecf54bb4b0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_461825ecf54bb4b0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_461825ecf54bb4b0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_461825ecf54bb4b0)]
    fn reference_461825ecf54bb4b0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_461825ecf54bb4b0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ca46029620d433d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CA46029620D433D4,
        GROUP_NAME,
        "count_rust_cm_js_ca46029620d433d4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ca46029620d433d4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ca46029620d433d4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ca46029620d433d4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ca46029620d433d4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ca46029620d433d4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ca46029620d433d4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ca46029620d433d4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ca46029620d433d4)]
    #[bench::space_run(args = (8usize), setup = setup_native_ca46029620d433d4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ca46029620d433d4)]
    #[bench::alternating(args = (10usize), setup = setup_native_ca46029620d433d4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ca46029620d433d4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ca46029620d433d4)]
    fn native_ca46029620d433d4(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ca46029620d433d4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ca46029620d433d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CA46029620D433D4,
        GROUP_NAME,
        "count_rust_cm_js_ca46029620d433d4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ca46029620d433d4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ca46029620d433d4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ca46029620d433d4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ca46029620d433d4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ca46029620d433d4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ca46029620d433d4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ca46029620d433d4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ca46029620d433d4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ca46029620d433d4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ca46029620d433d4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ca46029620d433d4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ca46029620d433d4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ca46029620d433d4)]
    fn reference_ca46029620d433d4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ca46029620d433d4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_42ab73ad40358801(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_42AB73AD40358801,
        GROUP_NAME,
        "count_rust_0_9_1_s_42ab73ad40358801"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_42ab73ad40358801)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_42ab73ad40358801)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_42ab73ad40358801)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_42ab73ad40358801)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_42ab73ad40358801)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_42ab73ad40358801)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_42ab73ad40358801)]
    #[bench::zero_run(args = (7usize), setup = setup_native_42ab73ad40358801)]
    #[bench::space_run(args = (8usize), setup = setup_native_42ab73ad40358801)]
    #[bench::newline_run(args = (9usize), setup = setup_native_42ab73ad40358801)]
    #[bench::alternating(args = (10usize), setup = setup_native_42ab73ad40358801)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_42ab73ad40358801)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_42ab73ad40358801)]
    fn native_42ab73ad40358801(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_42ab73ad40358801"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_42ab73ad40358801(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_42AB73AD40358801,
        GROUP_NAME,
        "count_rust_0_9_1_s_42ab73ad40358801"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_42ab73ad40358801)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_42ab73ad40358801)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_42ab73ad40358801)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_42ab73ad40358801)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_42ab73ad40358801)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_42ab73ad40358801)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_42ab73ad40358801)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_42ab73ad40358801)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_42ab73ad40358801)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_42ab73ad40358801)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_42ab73ad40358801)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_42ab73ad40358801)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_42ab73ad40358801)]
    fn reference_42ab73ad40358801(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_42ab73ad40358801"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3398fddf1c110b1d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3398FDDF1C110B1D,
        GROUP_NAME,
        "count_rust_i_b_musl_musllinux_3398fddf1c110b1d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3398fddf1c110b1d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3398fddf1c110b1d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3398fddf1c110b1d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3398fddf1c110b1d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3398fddf1c110b1d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3398fddf1c110b1d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3398fddf1c110b1d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3398fddf1c110b1d)]
    #[bench::space_run(args = (8usize), setup = setup_native_3398fddf1c110b1d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3398fddf1c110b1d)]
    #[bench::alternating(args = (10usize), setup = setup_native_3398fddf1c110b1d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3398fddf1c110b1d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3398fddf1c110b1d)]
    fn native_3398fddf1c110b1d(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3398fddf1c110b1d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3398fddf1c110b1d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3398FDDF1C110B1D,
        GROUP_NAME,
        "count_rust_i_b_musl_musllinux_3398fddf1c110b1d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3398fddf1c110b1d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3398fddf1c110b1d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3398fddf1c110b1d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3398fddf1c110b1d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3398fddf1c110b1d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3398fddf1c110b1d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3398fddf1c110b1d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3398fddf1c110b1d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3398fddf1c110b1d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3398fddf1c110b1d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3398fddf1c110b1d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3398fddf1c110b1d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3398fddf1c110b1d)]
    fn reference_3398fddf1c110b1d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3398fddf1c110b1d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8a65c835bce76e55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8A65C835BCE76E55,
        GROUP_NAME,
        "count_rust_i_b_linux_manylinux_8a65c835bce76e55"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8a65c835bce76e55)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8a65c835bce76e55)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8a65c835bce76e55)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8a65c835bce76e55)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8a65c835bce76e55)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8a65c835bce76e55)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8a65c835bce76e55)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8a65c835bce76e55)]
    #[bench::space_run(args = (8usize), setup = setup_native_8a65c835bce76e55)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8a65c835bce76e55)]
    #[bench::alternating(args = (10usize), setup = setup_native_8a65c835bce76e55)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8a65c835bce76e55)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8a65c835bce76e55)]
    fn native_8a65c835bce76e55(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8a65c835bce76e55"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8a65c835bce76e55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8A65C835BCE76E55,
        GROUP_NAME,
        "count_rust_i_b_linux_manylinux_8a65c835bce76e55"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8a65c835bce76e55)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8a65c835bce76e55)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8a65c835bce76e55)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8a65c835bce76e55)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8a65c835bce76e55)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8a65c835bce76e55)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8a65c835bce76e55)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8a65c835bce76e55)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8a65c835bce76e55)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8a65c835bce76e55)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8a65c835bce76e55)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8a65c835bce76e55)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8a65c835bce76e55)]
    fn reference_8a65c835bce76e55(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8a65c835bce76e55"
        );
        std::hint::black_box(result)
    }
    fn setup_native_03f837990a2d8636(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_03F837990A2D8636,
        GROUP_NAME,
        "count_rust_i_b_darwin_mac_03f837990a2d8636"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_03f837990a2d8636)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_03f837990a2d8636)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_03f837990a2d8636)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_03f837990a2d8636)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_03f837990a2d8636)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_03f837990a2d8636)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_03f837990a2d8636)]
    #[bench::zero_run(args = (7usize), setup = setup_native_03f837990a2d8636)]
    #[bench::space_run(args = (8usize), setup = setup_native_03f837990a2d8636)]
    #[bench::newline_run(args = (9usize), setup = setup_native_03f837990a2d8636)]
    #[bench::alternating(args = (10usize), setup = setup_native_03f837990a2d8636)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_03f837990a2d8636)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_03f837990a2d8636)]
    fn native_03f837990a2d8636(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_03f837990a2d8636"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_03f837990a2d8636(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_03F837990A2D8636,
        GROUP_NAME,
        "count_rust_i_b_darwin_mac_03f837990a2d8636"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_03f837990a2d8636)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_03f837990a2d8636)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_03f837990a2d8636)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_03f837990a2d8636)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_03f837990a2d8636)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_03f837990a2d8636)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_03f837990a2d8636)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_03f837990a2d8636)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_03f837990a2d8636)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_03f837990a2d8636)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_03f837990a2d8636)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_03f837990a2d8636)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_03f837990a2d8636)]
    fn reference_03f837990a2d8636(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_03f837990a2d8636"
        );
        std::hint::black_box(result)
    }
    fn setup_native_103886b79424b8cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_103886B79424B8CD,
        GROUP_NAME,
        "count_rust_i_b_android_linux_103886b79424b8cd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_103886b79424b8cd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_103886b79424b8cd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_103886b79424b8cd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_103886b79424b8cd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_103886b79424b8cd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_103886b79424b8cd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_103886b79424b8cd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_103886b79424b8cd)]
    #[bench::space_run(args = (8usize), setup = setup_native_103886b79424b8cd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_103886b79424b8cd)]
    #[bench::alternating(args = (10usize), setup = setup_native_103886b79424b8cd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_103886b79424b8cd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_103886b79424b8cd)]
    fn native_103886b79424b8cd(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_103886b79424b8cd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_103886b79424b8cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_103886B79424B8CD,
        GROUP_NAME,
        "count_rust_i_b_android_linux_103886b79424b8cd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_103886b79424b8cd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_103886b79424b8cd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_103886b79424b8cd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_103886b79424b8cd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_103886b79424b8cd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_103886b79424b8cd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_103886b79424b8cd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_103886b79424b8cd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_103886b79424b8cd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_103886b79424b8cd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_103886b79424b8cd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_103886b79424b8cd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_103886b79424b8cd)]
    fn reference_103886b79424b8cd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_103886b79424b8cd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c5e05f51ea2082da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C5E05F51EA2082DA,
        GROUP_NAME,
        "count_rust_mx_strip_doctest_ps1_c5e05f51ea2082da"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c5e05f51ea2082da)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c5e05f51ea2082da)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c5e05f51ea2082da)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c5e05f51ea2082da)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c5e05f51ea2082da)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c5e05f51ea2082da)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c5e05f51ea2082da)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c5e05f51ea2082da)]
    #[bench::space_run(args = (8usize), setup = setup_native_c5e05f51ea2082da)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c5e05f51ea2082da)]
    #[bench::alternating(args = (10usize), setup = setup_native_c5e05f51ea2082da)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c5e05f51ea2082da)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c5e05f51ea2082da)]
    fn native_c5e05f51ea2082da(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c5e05f51ea2082da"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c5e05f51ea2082da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C5E05F51EA2082DA,
        GROUP_NAME,
        "count_rust_mx_strip_doctest_ps1_c5e05f51ea2082da"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c5e05f51ea2082da)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c5e05f51ea2082da)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c5e05f51ea2082da)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c5e05f51ea2082da)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c5e05f51ea2082da)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c5e05f51ea2082da)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c5e05f51ea2082da)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c5e05f51ea2082da)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c5e05f51ea2082da)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c5e05f51ea2082da)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c5e05f51ea2082da)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c5e05f51ea2082da)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c5e05f51ea2082da)]
    fn reference_c5e05f51ea2082da(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c5e05f51ea2082da"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2e90e398aa8b2533(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2E90E398AA8B2533,
        GROUP_NAME,
        "count_rust_1_s_d_3_2e90e398aa8b2533"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2e90e398aa8b2533)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2e90e398aa8b2533)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2e90e398aa8b2533)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2e90e398aa8b2533)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2e90e398aa8b2533)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2e90e398aa8b2533)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2e90e398aa8b2533)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2e90e398aa8b2533)]
    #[bench::space_run(args = (8usize), setup = setup_native_2e90e398aa8b2533)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2e90e398aa8b2533)]
    #[bench::alternating(args = (10usize), setup = setup_native_2e90e398aa8b2533)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2e90e398aa8b2533)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2e90e398aa8b2533)]
    fn native_2e90e398aa8b2533(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2e90e398aa8b2533"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2e90e398aa8b2533(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2E90E398AA8B2533,
        GROUP_NAME,
        "count_rust_1_s_d_3_2e90e398aa8b2533"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2e90e398aa8b2533)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2e90e398aa8b2533)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2e90e398aa8b2533)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2e90e398aa8b2533)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2e90e398aa8b2533)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2e90e398aa8b2533)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2e90e398aa8b2533)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2e90e398aa8b2533)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2e90e398aa8b2533)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2e90e398aa8b2533)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2e90e398aa8b2533)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2e90e398aa8b2533)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2e90e398aa8b2533)]
    fn reference_2e90e398aa8b2533(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2e90e398aa8b2533"
        );
        std::hint::black_box(result)
    }
    fn setup_native_919661bd1d3ef544(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_919661BD1D3EF544,
        GROUP_NAME,
        "count_rust_i_https_ftp_www_919661bd1d3ef544"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_919661bd1d3ef544)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_919661bd1d3ef544)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_919661bd1d3ef544)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_919661bd1d3ef544)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_919661bd1d3ef544)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_919661bd1d3ef544)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_919661bd1d3ef544)]
    #[bench::zero_run(args = (7usize), setup = setup_native_919661bd1d3ef544)]
    #[bench::space_run(args = (8usize), setup = setup_native_919661bd1d3ef544)]
    #[bench::newline_run(args = (9usize), setup = setup_native_919661bd1d3ef544)]
    #[bench::alternating(args = (10usize), setup = setup_native_919661bd1d3ef544)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_919661bd1d3ef544)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_919661bd1d3ef544)]
    fn native_919661bd1d3ef544(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_919661bd1d3ef544"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_919661bd1d3ef544(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_919661BD1D3EF544,
        GROUP_NAME,
        "count_rust_i_https_ftp_www_919661bd1d3ef544"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_919661bd1d3ef544)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_919661bd1d3ef544)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_919661bd1d3ef544)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_919661bd1d3ef544)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_919661bd1d3ef544)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_919661bd1d3ef544)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_919661bd1d3ef544)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_919661bd1d3ef544)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_919661bd1d3ef544)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_919661bd1d3ef544)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_919661bd1d3ef544)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_919661bd1d3ef544)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_919661bd1d3ef544)]
    fn reference_919661bd1d3ef544(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_919661bd1d3ef544"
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
                criterion::BenchmarkId::new(NATIVE_50B934B9A02BFB9E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_50b934b9a02bfb9e(regime);
                    bencher.iter(|| native_50b934b9a02bfb9e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_50B934B9A02BFB9E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_50b934b9a02bfb9e(regime);
                    bencher.iter(|| reference_50b934b9a02bfb9e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_461825ECF54BB4B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_461825ecf54bb4b0(regime);
                    bencher.iter(|| native_461825ecf54bb4b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_461825ECF54BB4B0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_461825ecf54bb4b0(regime);
                    bencher.iter(|| reference_461825ecf54bb4b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CA46029620D433D4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ca46029620d433d4(regime);
                    bencher.iter(|| native_ca46029620d433d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CA46029620D433D4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ca46029620d433d4(regime);
                    bencher.iter(|| reference_ca46029620d433d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_42AB73AD40358801.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_42ab73ad40358801(regime);
                    bencher.iter(|| native_42ab73ad40358801(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_42AB73AD40358801.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_42ab73ad40358801(regime);
                    bencher.iter(|| reference_42ab73ad40358801(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3398FDDF1C110B1D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3398fddf1c110b1d(regime);
                    bencher.iter(|| native_3398fddf1c110b1d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3398FDDF1C110B1D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3398fddf1c110b1d(regime);
                    bencher.iter(|| reference_3398fddf1c110b1d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8A65C835BCE76E55.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8a65c835bce76e55(regime);
                    bencher.iter(|| native_8a65c835bce76e55(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8A65C835BCE76E55.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8a65c835bce76e55(regime);
                    bencher.iter(|| reference_8a65c835bce76e55(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_03F837990A2D8636.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_03f837990a2d8636(regime);
                    bencher.iter(|| native_03f837990a2d8636(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_03F837990A2D8636.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_03f837990a2d8636(regime);
                    bencher.iter(|| reference_03f837990a2d8636(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_103886B79424B8CD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_103886b79424b8cd(regime);
                    bencher.iter(|| native_103886b79424b8cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_103886B79424B8CD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_103886b79424b8cd(regime);
                    bencher.iter(|| reference_103886b79424b8cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C5E05F51EA2082DA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c5e05f51ea2082da(regime);
                    bencher.iter(|| native_c5e05f51ea2082da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C5E05F51EA2082DA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c5e05f51ea2082da(regime);
                    bencher.iter(|| reference_c5e05f51ea2082da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2E90E398AA8B2533.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2e90e398aa8b2533(regime);
                    bencher.iter(|| native_2e90e398aa8b2533(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2E90E398AA8B2533.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2e90e398aa8b2533(regime);
                    bencher.iter(|| reference_2e90e398aa8b2533(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_919661BD1D3EF544.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_919661bd1d3ef544(regime);
                    bencher.iter(|| native_919661bd1d3ef544(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_919661BD1D3EF544.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_919661bd1d3ef544(regime);
                    bencher.iter(|| reference_919661bd1d3ef544(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_50B934B9A02BFB9E , REFERENCE_50B934B9A02BFB9E , NATIVE_461825ECF54BB4B0 , REFERENCE_461825ECF54BB4B0 , NATIVE_CA46029620D433D4 , REFERENCE_CA46029620D433D4 , NATIVE_42AB73AD40358801 , REFERENCE_42AB73AD40358801 , NATIVE_3398FDDF1C110B1D , REFERENCE_3398FDDF1C110B1D , NATIVE_8A65C835BCE76E55 , REFERENCE_8A65C835BCE76E55 , NATIVE_03F837990A2D8636 , REFERENCE_03F837990A2D8636 , NATIVE_103886B79424B8CD , REFERENCE_103886B79424B8CD , NATIVE_C5E05F51EA2082DA , REFERENCE_C5E05F51EA2082DA , NATIVE_2E90E398AA8B2533 , REFERENCE_2E90E398AA8B2533 , NATIVE_919661BD1D3EF544 , REFERENCE_919661BD1D3EF544] , } , } ,);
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
