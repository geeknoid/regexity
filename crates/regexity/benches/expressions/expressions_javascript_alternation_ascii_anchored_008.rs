//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_alternation_ascii_anchored_008";
regexity::regex!(Native0, "^_$|output$|config", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^_$|output$|config", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "^(?:filter|find|map|reject)|While$",
    dialect = JavaScript
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^(?:filter|find|map|reject)|While$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "(?:g|s)etters|methods$", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "(?:g|s)etters|methods$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "\\.(?:j|t)sx?$|\\.mjs$", dialect = JavaScript);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "\\.(?:j|t)sx?$|\\.mjs$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "\\.(?:m|c)?js$|\\.json$|\\.node$",
    dialect = JavaScript
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "\\.(?:m|c)?js$|\\.json$|\\.node$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "\\.json5?$|\\.yarn-integrity$|yarn\\.lock$|\\.ya?ml",
    dialect = JavaScript
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "\\.json5?$|\\.yarn-integrity$|yarn\\.lock$|\\.ya?ml",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "Function(?:Expression|Declaration)$|Method$",
    dialect = JavaScript
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "Function(?:Expression|Declaration)$|Method$",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "[\\x00-\\x1f\\x7f ]|^<", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "[\\x00-\\x1f\\x7f ]|^<", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "\\/\\/|(?:^|\\/)\\.\\.?(?:$|\\/)",
    dialect = JavaScript
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "\\/\\/|(?:^|\\/)\\.\\.?(?:$|\\/)", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "\\/\\/|(?:^|\\/)\\.(?:\\/|$)",
    dialect = JavaScript
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "\\/\\/|(?:^|\\/)\\.(?:\\/|$)", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
static ENTRIES: [support::Entry; 10usize] = [
    support::Entry {
        local: 0usize,
        index: 12342usize,
        id: "86f74ba0808fcb39",
        pattern: "^_$|output$|config",
        engine: "ECMAScript RegExp",
        url: "https://github.com/rollup/rollup/blob/34b8b924c815ec9413d7821f6fd54cc615584a51/src/utils/options/mergeOptions.ts",
        dialect: "javascript",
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
        index: 9265usize,
        id: "77873cc04afa3bfa",
        pattern: "^(?:filter|find|map|reject)|While$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/lodash/lodash/blob/a666ba591064c8011988275790ad7d625279f09c/lodash.js",
        dialect: "javascript",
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
        index: 1096usize,
        id: "ff0aecfed1f9dfc2",
        pattern: "(?:g|s)etters|methods$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/no-empty-function.js",
        dialect: "javascript",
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
        index: 6611usize,
        id: "352c9e5429edd901",
        pattern: "\\.(?:j|t)sx?$|\\.mjs$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/constants.ts",
        dialect: "javascript",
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
        index: 6615usize,
        id: "6bb9021ad8bbcdc5",
        pattern: "\\.(?:m|c)?js$|\\.json$|\\.node$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/WebpackOptionsApply.js",
        dialect: "javascript",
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
        index: 6740usize,
        id: "0624e9a7ac56ab20",
        pattern: "\\.json5?$|\\.yarn-integrity$|yarn\\.lock$|\\.ya?ml",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/FileSystemInfo.js",
        dialect: "javascript",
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
        index: 4851usize,
        id: "6846650afad8f7fa",
        pattern: "Function(?:Expression|Declaration)$|Method$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/ssr/ssrTransform.ts",
        dialect: "javascript",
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
        index: 5811usize,
        id: "4812be44f594e152",
        pattern: "[\\x00-\\x1f\\x7f ]|^<",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-markdown/print/mdast.js",
        dialect: "javascript",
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
        index: 6876usize,
        id: "725ddd6cb9da60bc",
        pattern: "\\/\\/|(?:^|\\/)\\.\\.?(?:$|\\/)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/TypeScript/blob/5739027c9a7df24e27123f453a50c011b37717b6/packages/typescript/src/api/path.ts",
        dialect: "javascript",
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
        index: 6875usize,
        id: "301c410fc900a0cb",
        pattern: "\\/\\/|(?:^|\\/)\\.(?:\\/|$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/util/globUtils.js",
        dialect: "javascript",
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
];
mod measurements {
    use super::*;
    fn setup_rust_86f74ba0808fcb39(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_86F74BA0808FCB39,
        GROUP_NAME,
        "count_rust_output_config_86f74ba0808fcb39"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_86f74ba0808fcb39)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_86f74ba0808fcb39)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_86f74ba0808fcb39)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_86f74ba0808fcb39)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_86f74ba0808fcb39)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_86f74ba0808fcb39)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_86f74ba0808fcb39)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_86f74ba0808fcb39)]
    #[bench::space_run(args = (8usize), setup = setup_rust_86f74ba0808fcb39)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_86f74ba0808fcb39)]
    #[bench::alternating(args = (10usize), setup = setup_rust_86f74ba0808fcb39)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_86f74ba0808fcb39)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_86f74ba0808fcb39)]
    fn rust_86f74ba0808fcb39(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_86f74ba0808fcb39"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_86f74ba0808fcb39(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_86F74BA0808FCB39,
        GROUP_NAME,
        "count_rust_output_config_86f74ba0808fcb39"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_86f74ba0808fcb39)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_86f74ba0808fcb39)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_86f74ba0808fcb39)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_86f74ba0808fcb39)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_86f74ba0808fcb39)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_86f74ba0808fcb39)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_86f74ba0808fcb39)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_86f74ba0808fcb39)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_86f74ba0808fcb39)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_86f74ba0808fcb39)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_86f74ba0808fcb39)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_86f74ba0808fcb39)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_86f74ba0808fcb39)]
    fn reference_86f74ba0808fcb39(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_86f74ba0808fcb39"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_77873cc04afa3bfa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_77873CC04AFA3BFA,
        GROUP_NAME,
        "count_rust_filter_find_map_reject_77873cc04afa3bfa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_77873cc04afa3bfa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_77873cc04afa3bfa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_77873cc04afa3bfa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_77873cc04afa3bfa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_77873cc04afa3bfa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_77873cc04afa3bfa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_77873cc04afa3bfa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_77873cc04afa3bfa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_77873cc04afa3bfa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_77873cc04afa3bfa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_77873cc04afa3bfa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_77873cc04afa3bfa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_77873cc04afa3bfa)]
    fn rust_77873cc04afa3bfa(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_77873cc04afa3bfa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_77873cc04afa3bfa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_77873CC04AFA3BFA,
        GROUP_NAME,
        "count_rust_filter_find_map_reject_77873cc04afa3bfa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_77873cc04afa3bfa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_77873cc04afa3bfa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_77873cc04afa3bfa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_77873cc04afa3bfa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_77873cc04afa3bfa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_77873cc04afa3bfa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_77873cc04afa3bfa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_77873cc04afa3bfa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_77873cc04afa3bfa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_77873cc04afa3bfa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_77873cc04afa3bfa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_77873cc04afa3bfa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_77873cc04afa3bfa)]
    fn reference_77873cc04afa3bfa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_77873cc04afa3bfa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ff0aecfed1f9dfc2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FF0AECFED1F9DFC2,
        GROUP_NAME,
        "count_rust_g_s_etters_methods_ff0aecfed1f9dfc2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ff0aecfed1f9dfc2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ff0aecfed1f9dfc2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ff0aecfed1f9dfc2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ff0aecfed1f9dfc2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ff0aecfed1f9dfc2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ff0aecfed1f9dfc2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ff0aecfed1f9dfc2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ff0aecfed1f9dfc2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ff0aecfed1f9dfc2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ff0aecfed1f9dfc2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ff0aecfed1f9dfc2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ff0aecfed1f9dfc2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ff0aecfed1f9dfc2)]
    fn rust_ff0aecfed1f9dfc2(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ff0aecfed1f9dfc2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ff0aecfed1f9dfc2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FF0AECFED1F9DFC2,
        GROUP_NAME,
        "count_rust_g_s_etters_methods_ff0aecfed1f9dfc2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ff0aecfed1f9dfc2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ff0aecfed1f9dfc2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ff0aecfed1f9dfc2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ff0aecfed1f9dfc2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ff0aecfed1f9dfc2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ff0aecfed1f9dfc2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ff0aecfed1f9dfc2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ff0aecfed1f9dfc2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ff0aecfed1f9dfc2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ff0aecfed1f9dfc2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ff0aecfed1f9dfc2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ff0aecfed1f9dfc2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ff0aecfed1f9dfc2)]
    fn reference_ff0aecfed1f9dfc2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ff0aecfed1f9dfc2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_352c9e5429edd901(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_352C9E5429EDD901,
        GROUP_NAME,
        "count_rust_j_t_sx_mjs_352c9e5429edd901"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_352c9e5429edd901)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_352c9e5429edd901)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_352c9e5429edd901)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_352c9e5429edd901)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_352c9e5429edd901)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_352c9e5429edd901)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_352c9e5429edd901)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_352c9e5429edd901)]
    #[bench::space_run(args = (8usize), setup = setup_rust_352c9e5429edd901)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_352c9e5429edd901)]
    #[bench::alternating(args = (10usize), setup = setup_rust_352c9e5429edd901)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_352c9e5429edd901)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_352c9e5429edd901)]
    fn rust_352c9e5429edd901(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_352c9e5429edd901"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_352c9e5429edd901(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_352C9E5429EDD901,
        GROUP_NAME,
        "count_rust_j_t_sx_mjs_352c9e5429edd901"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_352c9e5429edd901)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_352c9e5429edd901)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_352c9e5429edd901)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_352c9e5429edd901)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_352c9e5429edd901)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_352c9e5429edd901)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_352c9e5429edd901)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_352c9e5429edd901)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_352c9e5429edd901)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_352c9e5429edd901)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_352c9e5429edd901)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_352c9e5429edd901)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_352c9e5429edd901)]
    fn reference_352c9e5429edd901(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_352c9e5429edd901"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6bb9021ad8bbcdc5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6BB9021AD8BBCDC5,
        GROUP_NAME,
        "count_rust_m_c_js_json_6bb9021ad8bbcdc5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6bb9021ad8bbcdc5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6bb9021ad8bbcdc5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6bb9021ad8bbcdc5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6bb9021ad8bbcdc5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6bb9021ad8bbcdc5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6bb9021ad8bbcdc5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6bb9021ad8bbcdc5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6bb9021ad8bbcdc5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6bb9021ad8bbcdc5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6bb9021ad8bbcdc5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6bb9021ad8bbcdc5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6bb9021ad8bbcdc5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6bb9021ad8bbcdc5)]
    fn rust_6bb9021ad8bbcdc5(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6bb9021ad8bbcdc5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6bb9021ad8bbcdc5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6BB9021AD8BBCDC5,
        GROUP_NAME,
        "count_rust_m_c_js_json_6bb9021ad8bbcdc5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6bb9021ad8bbcdc5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6bb9021ad8bbcdc5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6bb9021ad8bbcdc5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6bb9021ad8bbcdc5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6bb9021ad8bbcdc5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6bb9021ad8bbcdc5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6bb9021ad8bbcdc5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6bb9021ad8bbcdc5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6bb9021ad8bbcdc5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6bb9021ad8bbcdc5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6bb9021ad8bbcdc5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6bb9021ad8bbcdc5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6bb9021ad8bbcdc5)]
    fn reference_6bb9021ad8bbcdc5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6bb9021ad8bbcdc5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0624e9a7ac56ab20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0624E9A7AC56AB20,
        GROUP_NAME,
        "count_rust_json5_yarn_integrity_yarn_0624e9a7ac56ab20"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0624e9a7ac56ab20)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0624e9a7ac56ab20)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0624e9a7ac56ab20)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0624e9a7ac56ab20)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0624e9a7ac56ab20)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0624e9a7ac56ab20)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0624e9a7ac56ab20)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0624e9a7ac56ab20)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0624e9a7ac56ab20)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0624e9a7ac56ab20)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0624e9a7ac56ab20)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0624e9a7ac56ab20)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0624e9a7ac56ab20)]
    fn rust_0624e9a7ac56ab20(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0624e9a7ac56ab20"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0624e9a7ac56ab20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0624E9A7AC56AB20,
        GROUP_NAME,
        "count_rust_json5_yarn_integrity_yarn_0624e9a7ac56ab20"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0624e9a7ac56ab20)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0624e9a7ac56ab20)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0624e9a7ac56ab20)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0624e9a7ac56ab20)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0624e9a7ac56ab20)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0624e9a7ac56ab20)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0624e9a7ac56ab20)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0624e9a7ac56ab20)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0624e9a7ac56ab20)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0624e9a7ac56ab20)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0624e9a7ac56ab20)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0624e9a7ac56ab20)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0624e9a7ac56ab20)]
    fn reference_0624e9a7ac56ab20(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0624e9a7ac56ab20"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6846650afad8f7fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6846650AFAD8F7FA,
        GROUP_NAME,
        "count_rust_function_expression_declarat_6846650afad8f7fa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6846650afad8f7fa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6846650afad8f7fa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6846650afad8f7fa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6846650afad8f7fa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6846650afad8f7fa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6846650afad8f7fa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6846650afad8f7fa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6846650afad8f7fa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6846650afad8f7fa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6846650afad8f7fa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6846650afad8f7fa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6846650afad8f7fa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6846650afad8f7fa)]
    fn rust_6846650afad8f7fa(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6846650afad8f7fa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6846650afad8f7fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6846650AFAD8F7FA,
        GROUP_NAME,
        "count_rust_function_expression_declarat_6846650afad8f7fa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6846650afad8f7fa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6846650afad8f7fa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6846650afad8f7fa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6846650afad8f7fa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6846650afad8f7fa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6846650afad8f7fa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6846650afad8f7fa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6846650afad8f7fa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6846650afad8f7fa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6846650afad8f7fa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6846650afad8f7fa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6846650afad8f7fa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6846650afad8f7fa)]
    fn reference_6846650afad8f7fa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6846650afad8f7fa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4812be44f594e152(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4812BE44F594E152,
        GROUP_NAME,
        "count_rust_x00_x1f_x7f_4812be44f594e152"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4812be44f594e152)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4812be44f594e152)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4812be44f594e152)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4812be44f594e152)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4812be44f594e152)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4812be44f594e152)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4812be44f594e152)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4812be44f594e152)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4812be44f594e152)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4812be44f594e152)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4812be44f594e152)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4812be44f594e152)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4812be44f594e152)]
    fn rust_4812be44f594e152(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4812be44f594e152"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4812be44f594e152(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4812BE44F594E152,
        GROUP_NAME,
        "count_rust_x00_x1f_x7f_4812be44f594e152"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4812be44f594e152)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4812be44f594e152)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4812be44f594e152)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4812be44f594e152)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4812be44f594e152)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4812be44f594e152)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4812be44f594e152)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4812be44f594e152)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4812be44f594e152)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4812be44f594e152)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4812be44f594e152)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4812be44f594e152)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4812be44f594e152)]
    fn reference_4812be44f594e152(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4812be44f594e152"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_725ddd6cb9da60bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_725DDD6CB9DA60BC,
        GROUP_NAME,
        "count_rust_pattern_725ddd6cb9da60bc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_725ddd6cb9da60bc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_725ddd6cb9da60bc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_725ddd6cb9da60bc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_725ddd6cb9da60bc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_725ddd6cb9da60bc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_725ddd6cb9da60bc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_725ddd6cb9da60bc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_725ddd6cb9da60bc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_725ddd6cb9da60bc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_725ddd6cb9da60bc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_725ddd6cb9da60bc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_725ddd6cb9da60bc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_725ddd6cb9da60bc)]
    fn rust_725ddd6cb9da60bc(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_725ddd6cb9da60bc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_725ddd6cb9da60bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_725DDD6CB9DA60BC,
        GROUP_NAME,
        "count_rust_pattern_725ddd6cb9da60bc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_725ddd6cb9da60bc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_725ddd6cb9da60bc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_725ddd6cb9da60bc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_725ddd6cb9da60bc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_725ddd6cb9da60bc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_725ddd6cb9da60bc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_725ddd6cb9da60bc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_725ddd6cb9da60bc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_725ddd6cb9da60bc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_725ddd6cb9da60bc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_725ddd6cb9da60bc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_725ddd6cb9da60bc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_725ddd6cb9da60bc)]
    fn reference_725ddd6cb9da60bc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_725ddd6cb9da60bc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_301c410fc900a0cb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_301C410FC900A0CB,
        GROUP_NAME,
        "count_rust_pattern_301c410fc900a0cb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_301c410fc900a0cb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_301c410fc900a0cb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_301c410fc900a0cb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_301c410fc900a0cb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_301c410fc900a0cb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_301c410fc900a0cb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_301c410fc900a0cb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_301c410fc900a0cb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_301c410fc900a0cb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_301c410fc900a0cb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_301c410fc900a0cb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_301c410fc900a0cb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_301c410fc900a0cb)]
    fn rust_301c410fc900a0cb(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_301c410fc900a0cb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_301c410fc900a0cb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_301C410FC900A0CB,
        GROUP_NAME,
        "count_rust_pattern_301c410fc900a0cb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_301c410fc900a0cb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_301c410fc900a0cb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_301c410fc900a0cb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_301c410fc900a0cb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_301c410fc900a0cb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_301c410fc900a0cb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_301c410fc900a0cb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_301c410fc900a0cb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_301c410fc900a0cb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_301c410fc900a0cb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_301c410fc900a0cb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_301c410fc900a0cb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_301c410fc900a0cb)]
    fn reference_301c410fc900a0cb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_301c410fc900a0cb"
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
                criterion::BenchmarkId::new(RUST_86F74BA0808FCB39.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_86f74ba0808fcb39(regime);
                    bencher.iter(|| rust_86f74ba0808fcb39(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_86F74BA0808FCB39.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_86f74ba0808fcb39(regime);
                    bencher.iter(|| reference_86f74ba0808fcb39(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_77873CC04AFA3BFA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_77873cc04afa3bfa(regime);
                    bencher.iter(|| rust_77873cc04afa3bfa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_77873CC04AFA3BFA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_77873cc04afa3bfa(regime);
                    bencher.iter(|| reference_77873cc04afa3bfa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FF0AECFED1F9DFC2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ff0aecfed1f9dfc2(regime);
                    bencher.iter(|| rust_ff0aecfed1f9dfc2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FF0AECFED1F9DFC2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ff0aecfed1f9dfc2(regime);
                    bencher.iter(|| reference_ff0aecfed1f9dfc2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_352C9E5429EDD901.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_352c9e5429edd901(regime);
                    bencher.iter(|| rust_352c9e5429edd901(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_352C9E5429EDD901.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_352c9e5429edd901(regime);
                    bencher.iter(|| reference_352c9e5429edd901(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6BB9021AD8BBCDC5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6bb9021ad8bbcdc5(regime);
                    bencher.iter(|| rust_6bb9021ad8bbcdc5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6BB9021AD8BBCDC5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6bb9021ad8bbcdc5(regime);
                    bencher.iter(|| reference_6bb9021ad8bbcdc5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0624E9A7AC56AB20.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0624e9a7ac56ab20(regime);
                    bencher.iter(|| rust_0624e9a7ac56ab20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0624E9A7AC56AB20.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0624e9a7ac56ab20(regime);
                    bencher.iter(|| reference_0624e9a7ac56ab20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6846650AFAD8F7FA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6846650afad8f7fa(regime);
                    bencher.iter(|| rust_6846650afad8f7fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6846650AFAD8F7FA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6846650afad8f7fa(regime);
                    bencher.iter(|| reference_6846650afad8f7fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4812BE44F594E152.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4812be44f594e152(regime);
                    bencher.iter(|| rust_4812be44f594e152(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4812BE44F594E152.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4812be44f594e152(regime);
                    bencher.iter(|| reference_4812be44f594e152(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_725DDD6CB9DA60BC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_725ddd6cb9da60bc(regime);
                    bencher.iter(|| rust_725ddd6cb9da60bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_725DDD6CB9DA60BC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_725ddd6cb9da60bc(regime);
                    bencher.iter(|| reference_725ddd6cb9da60bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_301C410FC900A0CB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_301c410fc900a0cb(regime);
                    bencher.iter(|| rust_301c410fc900a0cb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_301C410FC900A0CB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_301c410fc900a0cb(regime);
                    bencher.iter(|| reference_301c410fc900a0cb(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_86F74BA0808FCB39 , REFERENCE_86F74BA0808FCB39 , RUST_77873CC04AFA3BFA , REFERENCE_77873CC04AFA3BFA , RUST_FF0AECFED1F9DFC2 , REFERENCE_FF0AECFED1F9DFC2 , RUST_352C9E5429EDD901 , REFERENCE_352C9E5429EDD901 , RUST_6BB9021AD8BBCDC5 , REFERENCE_6BB9021AD8BBCDC5 , RUST_0624E9A7AC56AB20 , REFERENCE_0624E9A7AC56AB20 , RUST_6846650AFAD8F7FA , REFERENCE_6846650AFAD8F7FA , RUST_4812BE44F594E152 , REFERENCE_4812BE44F594E152 , RUST_725DDD6CB9DA60BC , REFERENCE_725DDD6CB9DA60BC , RUST_301C410FC900A0CB , REFERENCE_301C410FC900A0CB] , } , } ,);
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
