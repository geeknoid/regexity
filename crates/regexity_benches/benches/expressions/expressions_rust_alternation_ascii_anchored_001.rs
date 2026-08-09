//! Count workloads for related rust expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_rust_alternation_ascii_anchored_001";
regexity::regex!(
    Native0,
    "(?i)(?:\\b|_)arm(?:v[0-7])?(?:\\b|_)",
    dialect = Rust
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Native1, "(?i)(?:\\b|_)arm(?:\\b|_)", dialect = Rust);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Native2,
    "(?i)(?:\\b|_)(?:aarch_?64|arm_?64)(?:\\b|_)",
    dialect = Rust
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Native3,
    "(?i)(?:\\b|_)(?:x86|i386|i686)(?:\\b|_)",
    dialect = Rust
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Native4,
    "(?i)(?:\\b|_)(?:x86[_-]64|x64|amd64)(?:\\b|_)",
    dialect = Rust
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Native5,
    "\\b[A-Z_][A-Za-z0-9_]*\\b|\\.[A-Za-z_][A-Za-z0-9_]*\\b",
    dialect = Rust
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Native6,
    "(?x)\n            # React vendored in Next.js dist/compiled (reactVendoredRe)\n            [/\\\\]next[/\\\\]dist[/\\\\]compiled[/\\\\](?:react|react-dom|react-server-dom-webpack|react-server-dom-turbopack|scheduler)[/\\\\]\n            # React in node_modules (reactNodeModulesRe)\n            | node_modules[/\\\\](?:react|react-dom|scheduler)[/\\\\]\n            # Next.js internals (nextInternalsRe)\n            | node_modules[/\\\\]next[/\\\\]\n            | [/\\\\]\\.next[/\\\\]static[/\\\\]chunks[/\\\\]webpack\\.js$\n            | edge-runtime-webpack\\.js$\n            | webpack-runtime\\.js$\n            ",
    dialect = Rust
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
static ENTRIES: [support::Entry; 7usize] = [
    support::Entry {
        local: 0usize,
        index: 1443usize,
        id: "0e248183e06c33f5",
        pattern: "(?i)(?:\\b|_)arm(?:v[0-7])?(?:\\b|_)",
        engine: "Rust regex",
        url: "https://github.com/jdx/mise/blob/1b78447a2850cd245dcf1636ebd699fc09cdc989/src/backend/asset_matcher.rs#L160",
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
        index: 1442usize,
        id: "fa740d2a06c1f02a",
        pattern: "(?i)(?:\\b|_)arm(?:\\b|_)",
        engine: "Rust regex",
        url: "https://github.com/jdx/mise/blob/1b78447a2850cd245dcf1636ebd699fc09cdc989/src/backend/asset_matcher.rs#L174",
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
        index: 1432usize,
        id: "ad66a5306ae55a09",
        pattern: "(?i)(?:\\b|_)(?:aarch_?64|arm_?64)(?:\\b|_)",
        engine: "Rust regex",
        url: "https://github.com/jdx/mise/blob/1b78447a2850cd245dcf1636ebd699fc09cdc989/src/backend/asset_matcher.rs#L152",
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
        index: 1441usize,
        id: "556df7db9ec5c0ed",
        pattern: "(?i)(?:\\b|_)(?:x86|i386|i686)(?:\\b|_)",
        engine: "Rust regex",
        url: "https://github.com/jdx/mise/blob/1b78447a2850cd245dcf1636ebd699fc09cdc989/src/backend/asset_matcher.rs#L156",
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
        index: 1440usize,
        id: "6c499558407b996c",
        pattern: "(?i)(?:\\b|_)(?:x86[_-]64|x64|amd64)(?:\\b|_)",
        engine: "Rust regex",
        url: "https://github.com/jdx/mise/blob/1b78447a2850cd245dcf1636ebd699fc09cdc989/src/backend/asset_matcher.rs#L148",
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
        index: 14381usize,
        id: "6015e2f2cc50ee67",
        pattern: "\\b[A-Z_][A-Za-z0-9_]*\\b|\\.[A-Za-z_][A-Za-z0-9_]*\\b",
        engine: "Rust regex",
        url: "https://github.com/jonathanong/no-mistakes/blob/e691b8cfed84cae682b0713e9299157201cc0557/crates/no-mistakes/src/codebase/swift/source/patterns.rs#L43",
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
        index: 14256usize,
        id: "c9c22a848e3911db",
        pattern: "(?x)\n            # React vendored in Next.js dist/compiled (reactVendoredRe)\n            [/\\\\]next[/\\\\]dist[/\\\\]compiled[/\\\\](?:react|react-dom|react-server-dom-webpack|react-server-dom-turbopack|scheduler)[/\\\\]\n            # React in node_modules (reactNodeModulesRe)\n            | node_modules[/\\\\](?:react|react-dom|scheduler)[/\\\\]\n            # Next.js internals (nextInternalsRe)\n            | node_modules[/\\\\]next[/\\\\]\n            | [/\\\\]\\.next[/\\\\]static[/\\\\]chunks[/\\\\]webpack\\.js$\n            | edge-runtime-webpack\\.js$\n            | webpack-runtime\\.js$\n            ",
        engine: "Rust regex",
        url: "https://github.com/vercel/next.js/blob/7421a868ad7eb878efcaa27cbc280b39e72ed757/crates/next-napi-bindings/src/next_api/utils.rs#L130",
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
    fn setup_native_0e248183e06c33f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0E248183E06C33F5,
        GROUP_NAME,
        "count_rust_i_b_arm_v_0e248183e06c33f5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0e248183e06c33f5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0e248183e06c33f5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0e248183e06c33f5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0e248183e06c33f5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0e248183e06c33f5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0e248183e06c33f5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0e248183e06c33f5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0e248183e06c33f5)]
    #[bench::space_run(args = (8usize), setup = setup_native_0e248183e06c33f5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0e248183e06c33f5)]
    #[bench::alternating(args = (10usize), setup = setup_native_0e248183e06c33f5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0e248183e06c33f5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0e248183e06c33f5)]
    fn native_0e248183e06c33f5(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0e248183e06c33f5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0e248183e06c33f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0E248183E06C33F5,
        GROUP_NAME,
        "count_rust_i_b_arm_v_0e248183e06c33f5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0e248183e06c33f5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0e248183e06c33f5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0e248183e06c33f5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0e248183e06c33f5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0e248183e06c33f5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0e248183e06c33f5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0e248183e06c33f5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0e248183e06c33f5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0e248183e06c33f5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0e248183e06c33f5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0e248183e06c33f5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0e248183e06c33f5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0e248183e06c33f5)]
    fn reference_0e248183e06c33f5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0e248183e06c33f5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fa740d2a06c1f02a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FA740D2A06C1F02A,
        GROUP_NAME,
        "count_rust_i_b_arm_b_fa740d2a06c1f02a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fa740d2a06c1f02a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fa740d2a06c1f02a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fa740d2a06c1f02a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fa740d2a06c1f02a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fa740d2a06c1f02a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fa740d2a06c1f02a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fa740d2a06c1f02a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fa740d2a06c1f02a)]
    #[bench::space_run(args = (8usize), setup = setup_native_fa740d2a06c1f02a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fa740d2a06c1f02a)]
    #[bench::alternating(args = (10usize), setup = setup_native_fa740d2a06c1f02a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fa740d2a06c1f02a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fa740d2a06c1f02a)]
    fn native_fa740d2a06c1f02a(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fa740d2a06c1f02a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fa740d2a06c1f02a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FA740D2A06C1F02A,
        GROUP_NAME,
        "count_rust_i_b_arm_b_fa740d2a06c1f02a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fa740d2a06c1f02a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fa740d2a06c1f02a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fa740d2a06c1f02a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fa740d2a06c1f02a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fa740d2a06c1f02a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fa740d2a06c1f02a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fa740d2a06c1f02a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fa740d2a06c1f02a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fa740d2a06c1f02a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fa740d2a06c1f02a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fa740d2a06c1f02a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fa740d2a06c1f02a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fa740d2a06c1f02a)]
    fn reference_fa740d2a06c1f02a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fa740d2a06c1f02a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ad66a5306ae55a09(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AD66A5306AE55A09,
        GROUP_NAME,
        "count_rust_i_b_aarch_64_ad66a5306ae55a09"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ad66a5306ae55a09)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ad66a5306ae55a09)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ad66a5306ae55a09)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ad66a5306ae55a09)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ad66a5306ae55a09)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ad66a5306ae55a09)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ad66a5306ae55a09)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ad66a5306ae55a09)]
    #[bench::space_run(args = (8usize), setup = setup_native_ad66a5306ae55a09)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ad66a5306ae55a09)]
    #[bench::alternating(args = (10usize), setup = setup_native_ad66a5306ae55a09)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ad66a5306ae55a09)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ad66a5306ae55a09)]
    fn native_ad66a5306ae55a09(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ad66a5306ae55a09"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ad66a5306ae55a09(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AD66A5306AE55A09,
        GROUP_NAME,
        "count_rust_i_b_aarch_64_ad66a5306ae55a09"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ad66a5306ae55a09)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ad66a5306ae55a09)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ad66a5306ae55a09)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ad66a5306ae55a09)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ad66a5306ae55a09)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ad66a5306ae55a09)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ad66a5306ae55a09)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ad66a5306ae55a09)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ad66a5306ae55a09)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ad66a5306ae55a09)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ad66a5306ae55a09)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ad66a5306ae55a09)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ad66a5306ae55a09)]
    fn reference_ad66a5306ae55a09(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ad66a5306ae55a09"
        );
        std::hint::black_box(result)
    }
    fn setup_native_556df7db9ec5c0ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_556DF7DB9EC5C0ED,
        GROUP_NAME,
        "count_rust_i_b_x86_i386_556df7db9ec5c0ed"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_556df7db9ec5c0ed)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_556df7db9ec5c0ed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_556df7db9ec5c0ed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_556df7db9ec5c0ed)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_556df7db9ec5c0ed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_556df7db9ec5c0ed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_556df7db9ec5c0ed)]
    #[bench::zero_run(args = (7usize), setup = setup_native_556df7db9ec5c0ed)]
    #[bench::space_run(args = (8usize), setup = setup_native_556df7db9ec5c0ed)]
    #[bench::newline_run(args = (9usize), setup = setup_native_556df7db9ec5c0ed)]
    #[bench::alternating(args = (10usize), setup = setup_native_556df7db9ec5c0ed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_556df7db9ec5c0ed)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_556df7db9ec5c0ed)]
    fn native_556df7db9ec5c0ed(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_556df7db9ec5c0ed"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_556df7db9ec5c0ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_556DF7DB9EC5C0ED,
        GROUP_NAME,
        "count_rust_i_b_x86_i386_556df7db9ec5c0ed"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_556df7db9ec5c0ed)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_556df7db9ec5c0ed)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_556df7db9ec5c0ed)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_556df7db9ec5c0ed)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_556df7db9ec5c0ed)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_556df7db9ec5c0ed)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_556df7db9ec5c0ed)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_556df7db9ec5c0ed)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_556df7db9ec5c0ed)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_556df7db9ec5c0ed)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_556df7db9ec5c0ed)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_556df7db9ec5c0ed)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_556df7db9ec5c0ed)]
    fn reference_556df7db9ec5c0ed(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_556df7db9ec5c0ed"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6c499558407b996c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6C499558407B996C,
        GROUP_NAME,
        "count_rust_i_b_x86_64_6c499558407b996c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6c499558407b996c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6c499558407b996c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6c499558407b996c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6c499558407b996c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6c499558407b996c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6c499558407b996c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6c499558407b996c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6c499558407b996c)]
    #[bench::space_run(args = (8usize), setup = setup_native_6c499558407b996c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6c499558407b996c)]
    #[bench::alternating(args = (10usize), setup = setup_native_6c499558407b996c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6c499558407b996c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6c499558407b996c)]
    fn native_6c499558407b996c(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6c499558407b996c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6c499558407b996c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6C499558407B996C,
        GROUP_NAME,
        "count_rust_i_b_x86_64_6c499558407b996c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6c499558407b996c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6c499558407b996c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6c499558407b996c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6c499558407b996c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6c499558407b996c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6c499558407b996c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6c499558407b996c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6c499558407b996c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6c499558407b996c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6c499558407b996c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6c499558407b996c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6c499558407b996c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6c499558407b996c)]
    fn reference_6c499558407b996c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6c499558407b996c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6015e2f2cc50ee67(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6015E2F2CC50EE67,
        GROUP_NAME,
        "count_rust_b_a_z_a_6015e2f2cc50ee67"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6015e2f2cc50ee67)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6015e2f2cc50ee67)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6015e2f2cc50ee67)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6015e2f2cc50ee67)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6015e2f2cc50ee67)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6015e2f2cc50ee67)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6015e2f2cc50ee67)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6015e2f2cc50ee67)]
    #[bench::space_run(args = (8usize), setup = setup_native_6015e2f2cc50ee67)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6015e2f2cc50ee67)]
    #[bench::alternating(args = (10usize), setup = setup_native_6015e2f2cc50ee67)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6015e2f2cc50ee67)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6015e2f2cc50ee67)]
    fn native_6015e2f2cc50ee67(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6015e2f2cc50ee67"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6015e2f2cc50ee67(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6015E2F2CC50EE67,
        GROUP_NAME,
        "count_rust_b_a_z_a_6015e2f2cc50ee67"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6015e2f2cc50ee67)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6015e2f2cc50ee67)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6015e2f2cc50ee67)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6015e2f2cc50ee67)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6015e2f2cc50ee67)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6015e2f2cc50ee67)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6015e2f2cc50ee67)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6015e2f2cc50ee67)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6015e2f2cc50ee67)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6015e2f2cc50ee67)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6015e2f2cc50ee67)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6015e2f2cc50ee67)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6015e2f2cc50ee67)]
    fn reference_6015e2f2cc50ee67(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6015e2f2cc50ee67"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c9c22a848e3911db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C9C22A848E3911DB,
        GROUP_NAME,
        "count_rust_x_react_vendored_in_c9c22a848e3911db"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c9c22a848e3911db)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c9c22a848e3911db)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c9c22a848e3911db)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c9c22a848e3911db)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c9c22a848e3911db)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c9c22a848e3911db)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c9c22a848e3911db)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c9c22a848e3911db)]
    #[bench::space_run(args = (8usize), setup = setup_native_c9c22a848e3911db)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c9c22a848e3911db)]
    #[bench::alternating(args = (10usize), setup = setup_native_c9c22a848e3911db)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c9c22a848e3911db)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c9c22a848e3911db)]
    fn native_c9c22a848e3911db(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c9c22a848e3911db"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c9c22a848e3911db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C9C22A848E3911DB,
        GROUP_NAME,
        "count_rust_x_react_vendored_in_c9c22a848e3911db"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c9c22a848e3911db)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c9c22a848e3911db)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c9c22a848e3911db)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c9c22a848e3911db)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c9c22a848e3911db)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c9c22a848e3911db)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c9c22a848e3911db)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c9c22a848e3911db)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c9c22a848e3911db)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c9c22a848e3911db)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c9c22a848e3911db)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c9c22a848e3911db)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c9c22a848e3911db)]
    fn reference_c9c22a848e3911db(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c9c22a848e3911db"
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
                criterion::BenchmarkId::new(NATIVE_0E248183E06C33F5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0e248183e06c33f5(regime);
                    bencher.iter(|| native_0e248183e06c33f5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0E248183E06C33F5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0e248183e06c33f5(regime);
                    bencher.iter(|| reference_0e248183e06c33f5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FA740D2A06C1F02A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fa740d2a06c1f02a(regime);
                    bencher.iter(|| native_fa740d2a06c1f02a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FA740D2A06C1F02A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fa740d2a06c1f02a(regime);
                    bencher.iter(|| reference_fa740d2a06c1f02a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AD66A5306AE55A09.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ad66a5306ae55a09(regime);
                    bencher.iter(|| native_ad66a5306ae55a09(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AD66A5306AE55A09.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ad66a5306ae55a09(regime);
                    bencher.iter(|| reference_ad66a5306ae55a09(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_556DF7DB9EC5C0ED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_556df7db9ec5c0ed(regime);
                    bencher.iter(|| native_556df7db9ec5c0ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_556DF7DB9EC5C0ED.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_556df7db9ec5c0ed(regime);
                    bencher.iter(|| reference_556df7db9ec5c0ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6C499558407B996C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6c499558407b996c(regime);
                    bencher.iter(|| native_6c499558407b996c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6C499558407B996C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6c499558407b996c(regime);
                    bencher.iter(|| reference_6c499558407b996c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6015E2F2CC50EE67.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6015e2f2cc50ee67(regime);
                    bencher.iter(|| native_6015e2f2cc50ee67(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6015E2F2CC50EE67.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6015e2f2cc50ee67(regime);
                    bencher.iter(|| reference_6015e2f2cc50ee67(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C9C22A848E3911DB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c9c22a848e3911db(regime);
                    bencher.iter(|| native_c9c22a848e3911db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C9C22A848E3911DB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c9c22a848e3911db(regime);
                    bencher.iter(|| reference_c9c22a848e3911db(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_0E248183E06C33F5 , REFERENCE_0E248183E06C33F5 , NATIVE_FA740D2A06C1F02A , REFERENCE_FA740D2A06C1F02A , NATIVE_AD66A5306AE55A09 , REFERENCE_AD66A5306AE55A09 , NATIVE_556DF7DB9EC5C0ED , REFERENCE_556DF7DB9EC5C0ED , NATIVE_6C499558407B996C , REFERENCE_6C499558407B996C , NATIVE_6015E2F2CC50EE67 , REFERENCE_6015E2F2CC50EE67 , NATIVE_C9C22A848E3911DB , REFERENCE_C9C22A848E3911DB] , } , } ,);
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
