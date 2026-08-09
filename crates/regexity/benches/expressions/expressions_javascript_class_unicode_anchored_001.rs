//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_class_unicode_anchored_001";
regexity::regex!(Native0, "^-[-\\d]", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^-[-\\d]", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^h\\d$", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^h\\d$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^\\/\\w:", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^\\/\\w:", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "[\\p{Space_Separator}\\t\\n\\f\\r]$",
    dialect = JavaScript
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "[\\p{Space_Separator}\\t\\n\\f\\r]$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "[\\r\\n\\u2028\\u2029]$", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "[\\r\\n\\u2028\\u2029]$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "\\s$", dialect = JavaScript);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "\\s$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "\\w$", dialect = JavaScript);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "\\w$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "\\s[a-z]$", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "\\s[a-z]$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, ".mdx$", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, ".mdx$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, ".ts$", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, ".ts$", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "\\smodule\\b", dialect = JavaScript);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "\\smodule\\b", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "intellisense.ts$", dialect = JavaScript);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "intellisense.ts$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "\\/index.html$", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "\\/index.html$", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "index.html$", dialect = JavaScript);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "index.html$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
static ENTRIES: [support::Entry; 14usize] = [
    support::Entry {
        local: 0usize,
        index: 10355usize,
        id: "f69a7580aa580157",
        pattern: "^-[-\\d]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/transitions/cssesc.ts",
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
        index: 12560usize,
        id: "61919381436d9b25",
        pattern: "^h\\d$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jquery/jquery/blob/71c0dd14927c41d1aab5ce5ef2687d7808a4186b/src/selector.js",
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
        index: 11836usize,
        id: "4997ce6ca2b5ace1",
        pattern: "^\\/\\w:",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/module-runner/sourcemap/interceptor.ts",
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
        index: 5707usize,
        id: "6688d76dd6da4189",
        pattern: "[\\p{Space_Separator}\\t\\n\\f\\r]$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-markdown/print/mdast.js",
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
        index: 5713usize,
        id: "ad61ef2bab7acb70",
        pattern: "[\\r\\n\\u2028\\u2029]$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/utils.ts",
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
        index: 8150usize,
        id: "b1ef001a090ce394",
        pattern: "\\s$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-handlebars/printer-glimmer.js",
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
        index: 8380usize,
        id: "b1fcd01a0918cf60",
        pattern: "\\w$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/no-warning-comments.js",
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
        index: 8341usize,
        id: "eb14336826090ca6",
        pattern: "\\s[a-z]$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-css/massage-ast/index.js",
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
        index: 3558usize,
        id: "4369caee367fde14",
        pattern: ".mdx$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/core/errors/dev/vite.ts",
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
        index: 3559usize,
        id: "bb19a3a73e9e1e80",
        pattern: ".ts$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/scripts/buildUtils.mjs",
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
    support::Entry {
        local: 10usize,
        index: 8357usize,
        id: "6e1a12040e8803b2",
        pattern: "\\smodule\\b",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/optimizer/scan.ts",
        dialect: "javascript",
        native: Some(native_count_10),
        rust: Some(rust_count_10),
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
        index: 13481usize,
        id: "6e9f878e895b813b",
        pattern: "intellisense.ts$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-browser/tsup.config.ts",
        dialect: "javascript",
        native: Some(native_count_11),
        rust: Some(rust_count_11),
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
        index: 6886usize,
        id: "a938f59c7310cd21",
        pattern: "\\/index.html$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro-rss/src/util.ts",
        dialect: "javascript",
        native: Some(native_count_12),
        rust: Some(rust_count_12),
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
        index: 13475usize,
        id: "e4dc02a59a47b732",
        pattern: "index.html$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/integrations/cloudflare/src/utils/cf-helpers.ts",
        dialect: "javascript",
        native: Some(native_count_13),
        rust: Some(rust_count_13),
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
    fn setup_native_f69a7580aa580157(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F69A7580AA580157,
        GROUP_NAME,
        "count_javascript_d_f69a7580aa580157"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f69a7580aa580157)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f69a7580aa580157)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f69a7580aa580157)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f69a7580aa580157)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f69a7580aa580157)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f69a7580aa580157)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f69a7580aa580157)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f69a7580aa580157)]
    #[bench::space_run(args = (8usize), setup = setup_native_f69a7580aa580157)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f69a7580aa580157)]
    #[bench::alternating(args = (10usize), setup = setup_native_f69a7580aa580157)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f69a7580aa580157)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f69a7580aa580157)]
    fn native_f69a7580aa580157(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f69a7580aa580157"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f69a7580aa580157(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F69A7580AA580157, GROUP_NAME, "count_rust_d_f69a7580aa580157")]
    #[bench::empty(args = (0usize), setup = setup_rust_f69a7580aa580157)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f69a7580aa580157)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f69a7580aa580157)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f69a7580aa580157)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f69a7580aa580157)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f69a7580aa580157)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f69a7580aa580157)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f69a7580aa580157)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f69a7580aa580157)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f69a7580aa580157)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f69a7580aa580157)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f69a7580aa580157)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f69a7580aa580157)]
    fn rust_f69a7580aa580157(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f69a7580aa580157"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f69a7580aa580157(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F69A7580AA580157,
        GROUP_NAME,
        "count_rust_d_f69a7580aa580157"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f69a7580aa580157)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f69a7580aa580157)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f69a7580aa580157)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f69a7580aa580157)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f69a7580aa580157)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f69a7580aa580157)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f69a7580aa580157)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f69a7580aa580157)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f69a7580aa580157)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f69a7580aa580157)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f69a7580aa580157)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f69a7580aa580157)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f69a7580aa580157)]
    fn reference_f69a7580aa580157(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f69a7580aa580157"
        );
        std::hint::black_box(result)
    }
    fn setup_native_61919381436d9b25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_61919381436D9B25,
        GROUP_NAME,
        "count_javascript_h_d_61919381436d9b25"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_61919381436d9b25)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_61919381436d9b25)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_61919381436d9b25)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_61919381436d9b25)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_61919381436d9b25)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_61919381436d9b25)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_61919381436d9b25)]
    #[bench::zero_run(args = (7usize), setup = setup_native_61919381436d9b25)]
    #[bench::space_run(args = (8usize), setup = setup_native_61919381436d9b25)]
    #[bench::newline_run(args = (9usize), setup = setup_native_61919381436d9b25)]
    #[bench::alternating(args = (10usize), setup = setup_native_61919381436d9b25)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_61919381436d9b25)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_61919381436d9b25)]
    fn native_61919381436d9b25(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_61919381436d9b25"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_61919381436d9b25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_61919381436D9B25, GROUP_NAME, "count_rust_h_d_61919381436d9b25")]
    #[bench::empty(args = (0usize), setup = setup_rust_61919381436d9b25)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_61919381436d9b25)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_61919381436d9b25)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_61919381436d9b25)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_61919381436d9b25)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_61919381436d9b25)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_61919381436d9b25)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_61919381436d9b25)]
    #[bench::space_run(args = (8usize), setup = setup_rust_61919381436d9b25)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_61919381436d9b25)]
    #[bench::alternating(args = (10usize), setup = setup_rust_61919381436d9b25)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_61919381436d9b25)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_61919381436d9b25)]
    fn rust_61919381436d9b25(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_61919381436d9b25"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_61919381436d9b25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_61919381436D9B25,
        GROUP_NAME,
        "count_rust_h_d_61919381436d9b25"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_61919381436d9b25)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_61919381436d9b25)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_61919381436d9b25)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_61919381436d9b25)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_61919381436d9b25)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_61919381436d9b25)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_61919381436d9b25)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_61919381436d9b25)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_61919381436d9b25)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_61919381436d9b25)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_61919381436d9b25)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_61919381436d9b25)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_61919381436d9b25)]
    fn reference_61919381436d9b25(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_61919381436d9b25"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4997ce6ca2b5ace1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4997CE6CA2B5ACE1,
        GROUP_NAME,
        "count_javascript_w_4997ce6ca2b5ace1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4997ce6ca2b5ace1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4997ce6ca2b5ace1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4997ce6ca2b5ace1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4997ce6ca2b5ace1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4997ce6ca2b5ace1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4997ce6ca2b5ace1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4997ce6ca2b5ace1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4997ce6ca2b5ace1)]
    #[bench::space_run(args = (8usize), setup = setup_native_4997ce6ca2b5ace1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4997ce6ca2b5ace1)]
    #[bench::alternating(args = (10usize), setup = setup_native_4997ce6ca2b5ace1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4997ce6ca2b5ace1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4997ce6ca2b5ace1)]
    fn native_4997ce6ca2b5ace1(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4997ce6ca2b5ace1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4997ce6ca2b5ace1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_4997CE6CA2B5ACE1, GROUP_NAME, "count_rust_w_4997ce6ca2b5ace1")]
    #[bench::empty(args = (0usize), setup = setup_rust_4997ce6ca2b5ace1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4997ce6ca2b5ace1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4997ce6ca2b5ace1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4997ce6ca2b5ace1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4997ce6ca2b5ace1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4997ce6ca2b5ace1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4997ce6ca2b5ace1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4997ce6ca2b5ace1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4997ce6ca2b5ace1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4997ce6ca2b5ace1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4997ce6ca2b5ace1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4997ce6ca2b5ace1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4997ce6ca2b5ace1)]
    fn rust_4997ce6ca2b5ace1(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4997ce6ca2b5ace1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4997ce6ca2b5ace1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4997CE6CA2B5ACE1,
        GROUP_NAME,
        "count_rust_w_4997ce6ca2b5ace1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4997ce6ca2b5ace1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4997ce6ca2b5ace1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4997ce6ca2b5ace1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4997ce6ca2b5ace1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4997ce6ca2b5ace1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4997ce6ca2b5ace1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4997ce6ca2b5ace1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4997ce6ca2b5ace1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4997ce6ca2b5ace1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4997ce6ca2b5ace1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4997ce6ca2b5ace1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4997ce6ca2b5ace1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4997ce6ca2b5ace1)]
    fn reference_4997ce6ca2b5ace1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4997ce6ca2b5ace1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6688d76dd6da4189(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6688D76DD6DA4189,
        GROUP_NAME,
        "count_rust_p_space_separator_t_6688d76dd6da4189"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6688d76dd6da4189)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6688d76dd6da4189)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6688d76dd6da4189)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6688d76dd6da4189)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6688d76dd6da4189)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6688d76dd6da4189)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6688d76dd6da4189)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6688d76dd6da4189)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6688d76dd6da4189)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6688d76dd6da4189)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6688d76dd6da4189)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6688d76dd6da4189)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6688d76dd6da4189)]
    fn rust_6688d76dd6da4189(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6688d76dd6da4189"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6688d76dd6da4189(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6688D76DD6DA4189,
        GROUP_NAME,
        "count_rust_p_space_separator_t_6688d76dd6da4189"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6688d76dd6da4189)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6688d76dd6da4189)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6688d76dd6da4189)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6688d76dd6da4189)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6688d76dd6da4189)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6688d76dd6da4189)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6688d76dd6da4189)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6688d76dd6da4189)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6688d76dd6da4189)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6688d76dd6da4189)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6688d76dd6da4189)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6688d76dd6da4189)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6688d76dd6da4189)]
    fn reference_6688d76dd6da4189(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6688d76dd6da4189"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ad61ef2bab7acb70(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AD61EF2BAB7ACB70,
        GROUP_NAME,
        "count_rust_r_n_u2028_u2029_ad61ef2bab7acb70"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ad61ef2bab7acb70)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ad61ef2bab7acb70)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ad61ef2bab7acb70)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ad61ef2bab7acb70)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ad61ef2bab7acb70)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ad61ef2bab7acb70)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ad61ef2bab7acb70)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ad61ef2bab7acb70)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ad61ef2bab7acb70)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ad61ef2bab7acb70)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ad61ef2bab7acb70)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ad61ef2bab7acb70)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ad61ef2bab7acb70)]
    fn rust_ad61ef2bab7acb70(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ad61ef2bab7acb70"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ad61ef2bab7acb70(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AD61EF2BAB7ACB70,
        GROUP_NAME,
        "count_rust_r_n_u2028_u2029_ad61ef2bab7acb70"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ad61ef2bab7acb70)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ad61ef2bab7acb70)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ad61ef2bab7acb70)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ad61ef2bab7acb70)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ad61ef2bab7acb70)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ad61ef2bab7acb70)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ad61ef2bab7acb70)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ad61ef2bab7acb70)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ad61ef2bab7acb70)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ad61ef2bab7acb70)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ad61ef2bab7acb70)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ad61ef2bab7acb70)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ad61ef2bab7acb70)]
    fn reference_ad61ef2bab7acb70(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ad61ef2bab7acb70"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b1ef001a090ce394(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B1EF001A090CE394,
        GROUP_NAME,
        "count_javascript_s_b1ef001a090ce394"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b1ef001a090ce394)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b1ef001a090ce394)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b1ef001a090ce394)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b1ef001a090ce394)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b1ef001a090ce394)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b1ef001a090ce394)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b1ef001a090ce394)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b1ef001a090ce394)]
    #[bench::space_run(args = (8usize), setup = setup_native_b1ef001a090ce394)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b1ef001a090ce394)]
    #[bench::alternating(args = (10usize), setup = setup_native_b1ef001a090ce394)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b1ef001a090ce394)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b1ef001a090ce394)]
    fn native_b1ef001a090ce394(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b1ef001a090ce394"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b1ef001a090ce394(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B1EF001A090CE394, GROUP_NAME, "count_rust_s_b1ef001a090ce394")]
    #[bench::empty(args = (0usize), setup = setup_rust_b1ef001a090ce394)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b1ef001a090ce394)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b1ef001a090ce394)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b1ef001a090ce394)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b1ef001a090ce394)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b1ef001a090ce394)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b1ef001a090ce394)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b1ef001a090ce394)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b1ef001a090ce394)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b1ef001a090ce394)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b1ef001a090ce394)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b1ef001a090ce394)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b1ef001a090ce394)]
    fn rust_b1ef001a090ce394(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b1ef001a090ce394"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b1ef001a090ce394(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B1EF001A090CE394,
        GROUP_NAME,
        "count_rust_s_b1ef001a090ce394"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b1ef001a090ce394)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b1ef001a090ce394)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b1ef001a090ce394)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b1ef001a090ce394)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b1ef001a090ce394)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b1ef001a090ce394)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b1ef001a090ce394)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b1ef001a090ce394)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b1ef001a090ce394)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b1ef001a090ce394)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b1ef001a090ce394)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b1ef001a090ce394)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b1ef001a090ce394)]
    fn reference_b1ef001a090ce394(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b1ef001a090ce394"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b1fcd01a0918cf60(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B1FCD01A0918CF60,
        GROUP_NAME,
        "count_javascript_w_b1fcd01a0918cf60"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b1fcd01a0918cf60)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b1fcd01a0918cf60)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b1fcd01a0918cf60)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b1fcd01a0918cf60)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b1fcd01a0918cf60)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b1fcd01a0918cf60)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b1fcd01a0918cf60)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b1fcd01a0918cf60)]
    #[bench::space_run(args = (8usize), setup = setup_native_b1fcd01a0918cf60)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b1fcd01a0918cf60)]
    #[bench::alternating(args = (10usize), setup = setup_native_b1fcd01a0918cf60)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b1fcd01a0918cf60)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b1fcd01a0918cf60)]
    fn native_b1fcd01a0918cf60(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b1fcd01a0918cf60"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b1fcd01a0918cf60(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B1FCD01A0918CF60, GROUP_NAME, "count_rust_w_b1fcd01a0918cf60")]
    #[bench::empty(args = (0usize), setup = setup_rust_b1fcd01a0918cf60)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b1fcd01a0918cf60)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b1fcd01a0918cf60)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b1fcd01a0918cf60)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b1fcd01a0918cf60)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b1fcd01a0918cf60)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b1fcd01a0918cf60)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b1fcd01a0918cf60)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b1fcd01a0918cf60)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b1fcd01a0918cf60)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b1fcd01a0918cf60)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b1fcd01a0918cf60)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b1fcd01a0918cf60)]
    fn rust_b1fcd01a0918cf60(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b1fcd01a0918cf60"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b1fcd01a0918cf60(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B1FCD01A0918CF60,
        GROUP_NAME,
        "count_rust_w_b1fcd01a0918cf60"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b1fcd01a0918cf60)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b1fcd01a0918cf60)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b1fcd01a0918cf60)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b1fcd01a0918cf60)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b1fcd01a0918cf60)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b1fcd01a0918cf60)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b1fcd01a0918cf60)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b1fcd01a0918cf60)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b1fcd01a0918cf60)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b1fcd01a0918cf60)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b1fcd01a0918cf60)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b1fcd01a0918cf60)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b1fcd01a0918cf60)]
    fn reference_b1fcd01a0918cf60(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b1fcd01a0918cf60"
        );
        std::hint::black_box(result)
    }
    fn setup_native_eb14336826090ca6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EB14336826090CA6,
        GROUP_NAME,
        "count_javascript_s_a_z_eb14336826090ca6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_eb14336826090ca6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_eb14336826090ca6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_eb14336826090ca6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_eb14336826090ca6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_eb14336826090ca6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_eb14336826090ca6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_eb14336826090ca6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_eb14336826090ca6)]
    #[bench::space_run(args = (8usize), setup = setup_native_eb14336826090ca6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_eb14336826090ca6)]
    #[bench::alternating(args = (10usize), setup = setup_native_eb14336826090ca6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_eb14336826090ca6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_eb14336826090ca6)]
    fn native_eb14336826090ca6(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_eb14336826090ca6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eb14336826090ca6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_EB14336826090CA6, GROUP_NAME, "count_rust_s_a_z_eb14336826090ca6")]
    #[bench::empty(args = (0usize), setup = setup_rust_eb14336826090ca6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eb14336826090ca6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eb14336826090ca6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eb14336826090ca6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eb14336826090ca6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eb14336826090ca6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eb14336826090ca6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eb14336826090ca6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eb14336826090ca6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eb14336826090ca6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eb14336826090ca6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eb14336826090ca6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eb14336826090ca6)]
    fn rust_eb14336826090ca6(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eb14336826090ca6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eb14336826090ca6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EB14336826090CA6,
        GROUP_NAME,
        "count_rust_s_a_z_eb14336826090ca6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eb14336826090ca6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eb14336826090ca6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eb14336826090ca6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eb14336826090ca6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eb14336826090ca6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eb14336826090ca6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eb14336826090ca6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eb14336826090ca6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eb14336826090ca6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eb14336826090ca6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eb14336826090ca6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eb14336826090ca6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eb14336826090ca6)]
    fn reference_eb14336826090ca6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eb14336826090ca6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4369caee367fde14(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4369CAEE367FDE14,
        GROUP_NAME,
        "count_javascript_mdx_4369caee367fde14"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4369caee367fde14)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4369caee367fde14)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4369caee367fde14)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4369caee367fde14)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4369caee367fde14)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4369caee367fde14)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4369caee367fde14)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4369caee367fde14)]
    #[bench::space_run(args = (8usize), setup = setup_native_4369caee367fde14)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4369caee367fde14)]
    #[bench::alternating(args = (10usize), setup = setup_native_4369caee367fde14)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4369caee367fde14)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4369caee367fde14)]
    fn native_4369caee367fde14(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4369caee367fde14"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4369caee367fde14(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_4369CAEE367FDE14, GROUP_NAME, "count_rust_mdx_4369caee367fde14")]
    #[bench::empty(args = (0usize), setup = setup_rust_4369caee367fde14)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4369caee367fde14)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4369caee367fde14)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4369caee367fde14)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4369caee367fde14)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4369caee367fde14)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4369caee367fde14)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4369caee367fde14)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4369caee367fde14)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4369caee367fde14)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4369caee367fde14)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4369caee367fde14)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4369caee367fde14)]
    fn rust_4369caee367fde14(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4369caee367fde14"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4369caee367fde14(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4369CAEE367FDE14,
        GROUP_NAME,
        "count_rust_mdx_4369caee367fde14"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4369caee367fde14)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4369caee367fde14)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4369caee367fde14)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4369caee367fde14)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4369caee367fde14)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4369caee367fde14)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4369caee367fde14)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4369caee367fde14)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4369caee367fde14)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4369caee367fde14)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4369caee367fde14)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4369caee367fde14)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4369caee367fde14)]
    fn reference_4369caee367fde14(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4369caee367fde14"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bb19a3a73e9e1e80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BB19A3A73E9E1E80,
        GROUP_NAME,
        "count_javascript_ts_bb19a3a73e9e1e80"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bb19a3a73e9e1e80)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bb19a3a73e9e1e80)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bb19a3a73e9e1e80)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bb19a3a73e9e1e80)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bb19a3a73e9e1e80)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bb19a3a73e9e1e80)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bb19a3a73e9e1e80)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bb19a3a73e9e1e80)]
    #[bench::space_run(args = (8usize), setup = setup_native_bb19a3a73e9e1e80)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bb19a3a73e9e1e80)]
    #[bench::alternating(args = (10usize), setup = setup_native_bb19a3a73e9e1e80)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bb19a3a73e9e1e80)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bb19a3a73e9e1e80)]
    fn native_bb19a3a73e9e1e80(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bb19a3a73e9e1e80"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bb19a3a73e9e1e80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_BB19A3A73E9E1E80, GROUP_NAME, "count_rust_ts_bb19a3a73e9e1e80")]
    #[bench::empty(args = (0usize), setup = setup_rust_bb19a3a73e9e1e80)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bb19a3a73e9e1e80)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bb19a3a73e9e1e80)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bb19a3a73e9e1e80)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bb19a3a73e9e1e80)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bb19a3a73e9e1e80)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bb19a3a73e9e1e80)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bb19a3a73e9e1e80)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bb19a3a73e9e1e80)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bb19a3a73e9e1e80)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bb19a3a73e9e1e80)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bb19a3a73e9e1e80)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bb19a3a73e9e1e80)]
    fn rust_bb19a3a73e9e1e80(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bb19a3a73e9e1e80"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bb19a3a73e9e1e80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BB19A3A73E9E1E80,
        GROUP_NAME,
        "count_rust_ts_bb19a3a73e9e1e80"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bb19a3a73e9e1e80)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bb19a3a73e9e1e80)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bb19a3a73e9e1e80)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bb19a3a73e9e1e80)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bb19a3a73e9e1e80)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bb19a3a73e9e1e80)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bb19a3a73e9e1e80)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bb19a3a73e9e1e80)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bb19a3a73e9e1e80)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bb19a3a73e9e1e80)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bb19a3a73e9e1e80)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bb19a3a73e9e1e80)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bb19a3a73e9e1e80)]
    fn reference_bb19a3a73e9e1e80(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bb19a3a73e9e1e80"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6e1a12040e8803b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6E1A12040E8803B2,
        GROUP_NAME,
        "count_javascript_smodule_b_6e1a12040e8803b2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6e1a12040e8803b2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6e1a12040e8803b2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6e1a12040e8803b2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6e1a12040e8803b2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6e1a12040e8803b2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6e1a12040e8803b2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6e1a12040e8803b2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6e1a12040e8803b2)]
    #[bench::space_run(args = (8usize), setup = setup_native_6e1a12040e8803b2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6e1a12040e8803b2)]
    #[bench::alternating(args = (10usize), setup = setup_native_6e1a12040e8803b2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6e1a12040e8803b2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6e1a12040e8803b2)]
    fn native_6e1a12040e8803b2(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6e1a12040e8803b2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6e1a12040e8803b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6E1A12040E8803B2,
        GROUP_NAME,
        "count_rust_smodule_b_6e1a12040e8803b2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6e1a12040e8803b2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6e1a12040e8803b2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6e1a12040e8803b2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6e1a12040e8803b2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6e1a12040e8803b2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6e1a12040e8803b2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6e1a12040e8803b2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6e1a12040e8803b2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6e1a12040e8803b2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6e1a12040e8803b2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6e1a12040e8803b2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6e1a12040e8803b2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6e1a12040e8803b2)]
    fn rust_6e1a12040e8803b2(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6e1a12040e8803b2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6e1a12040e8803b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6E1A12040E8803B2,
        GROUP_NAME,
        "count_rust_smodule_b_6e1a12040e8803b2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6e1a12040e8803b2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6e1a12040e8803b2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6e1a12040e8803b2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6e1a12040e8803b2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6e1a12040e8803b2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6e1a12040e8803b2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6e1a12040e8803b2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6e1a12040e8803b2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6e1a12040e8803b2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6e1a12040e8803b2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6e1a12040e8803b2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6e1a12040e8803b2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6e1a12040e8803b2)]
    fn reference_6e1a12040e8803b2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6e1a12040e8803b2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6e9f878e895b813b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6E9F878E895B813B,
        GROUP_NAME,
        "count_javascript_intellisense_ts_6e9f878e895b813b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6e9f878e895b813b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6e9f878e895b813b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6e9f878e895b813b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6e9f878e895b813b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6e9f878e895b813b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6e9f878e895b813b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6e9f878e895b813b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6e9f878e895b813b)]
    #[bench::space_run(args = (8usize), setup = setup_native_6e9f878e895b813b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6e9f878e895b813b)]
    #[bench::alternating(args = (10usize), setup = setup_native_6e9f878e895b813b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6e9f878e895b813b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6e9f878e895b813b)]
    fn native_6e9f878e895b813b(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6e9f878e895b813b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6e9f878e895b813b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6E9F878E895B813B,
        GROUP_NAME,
        "count_rust_intellisense_ts_6e9f878e895b813b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6e9f878e895b813b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6e9f878e895b813b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6e9f878e895b813b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6e9f878e895b813b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6e9f878e895b813b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6e9f878e895b813b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6e9f878e895b813b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6e9f878e895b813b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6e9f878e895b813b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6e9f878e895b813b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6e9f878e895b813b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6e9f878e895b813b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6e9f878e895b813b)]
    fn rust_6e9f878e895b813b(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6e9f878e895b813b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6e9f878e895b813b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6E9F878E895B813B,
        GROUP_NAME,
        "count_rust_intellisense_ts_6e9f878e895b813b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6e9f878e895b813b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6e9f878e895b813b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6e9f878e895b813b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6e9f878e895b813b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6e9f878e895b813b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6e9f878e895b813b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6e9f878e895b813b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6e9f878e895b813b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6e9f878e895b813b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6e9f878e895b813b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6e9f878e895b813b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6e9f878e895b813b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6e9f878e895b813b)]
    fn reference_6e9f878e895b813b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6e9f878e895b813b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a938f59c7310cd21(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A938F59C7310CD21,
        GROUP_NAME,
        "count_javascript_index_html_a938f59c7310cd21"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a938f59c7310cd21)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a938f59c7310cd21)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a938f59c7310cd21)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a938f59c7310cd21)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a938f59c7310cd21)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a938f59c7310cd21)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a938f59c7310cd21)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a938f59c7310cd21)]
    #[bench::space_run(args = (8usize), setup = setup_native_a938f59c7310cd21)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a938f59c7310cd21)]
    #[bench::alternating(args = (10usize), setup = setup_native_a938f59c7310cd21)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a938f59c7310cd21)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a938f59c7310cd21)]
    fn native_a938f59c7310cd21(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a938f59c7310cd21"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a938f59c7310cd21(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A938F59C7310CD21,
        GROUP_NAME,
        "count_rust_index_html_a938f59c7310cd21"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a938f59c7310cd21)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a938f59c7310cd21)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a938f59c7310cd21)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a938f59c7310cd21)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a938f59c7310cd21)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a938f59c7310cd21)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a938f59c7310cd21)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a938f59c7310cd21)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a938f59c7310cd21)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a938f59c7310cd21)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a938f59c7310cd21)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a938f59c7310cd21)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a938f59c7310cd21)]
    fn rust_a938f59c7310cd21(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a938f59c7310cd21"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a938f59c7310cd21(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A938F59C7310CD21,
        GROUP_NAME,
        "count_rust_index_html_a938f59c7310cd21"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a938f59c7310cd21)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a938f59c7310cd21)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a938f59c7310cd21)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a938f59c7310cd21)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a938f59c7310cd21)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a938f59c7310cd21)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a938f59c7310cd21)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a938f59c7310cd21)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a938f59c7310cd21)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a938f59c7310cd21)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a938f59c7310cd21)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a938f59c7310cd21)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a938f59c7310cd21)]
    fn reference_a938f59c7310cd21(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a938f59c7310cd21"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e4dc02a59a47b732(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E4DC02A59A47B732,
        GROUP_NAME,
        "count_javascript_index_html_e4dc02a59a47b732"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e4dc02a59a47b732)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e4dc02a59a47b732)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e4dc02a59a47b732)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e4dc02a59a47b732)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e4dc02a59a47b732)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e4dc02a59a47b732)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e4dc02a59a47b732)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e4dc02a59a47b732)]
    #[bench::space_run(args = (8usize), setup = setup_native_e4dc02a59a47b732)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e4dc02a59a47b732)]
    #[bench::alternating(args = (10usize), setup = setup_native_e4dc02a59a47b732)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e4dc02a59a47b732)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e4dc02a59a47b732)]
    fn native_e4dc02a59a47b732(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e4dc02a59a47b732"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e4dc02a59a47b732(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E4DC02A59A47B732,
        GROUP_NAME,
        "count_rust_index_html_e4dc02a59a47b732"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e4dc02a59a47b732)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e4dc02a59a47b732)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e4dc02a59a47b732)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e4dc02a59a47b732)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e4dc02a59a47b732)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e4dc02a59a47b732)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e4dc02a59a47b732)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e4dc02a59a47b732)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e4dc02a59a47b732)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e4dc02a59a47b732)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e4dc02a59a47b732)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e4dc02a59a47b732)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e4dc02a59a47b732)]
    fn rust_e4dc02a59a47b732(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e4dc02a59a47b732"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e4dc02a59a47b732(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E4DC02A59A47B732,
        GROUP_NAME,
        "count_rust_index_html_e4dc02a59a47b732"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e4dc02a59a47b732)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e4dc02a59a47b732)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e4dc02a59a47b732)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e4dc02a59a47b732)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e4dc02a59a47b732)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e4dc02a59a47b732)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e4dc02a59a47b732)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e4dc02a59a47b732)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e4dc02a59a47b732)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e4dc02a59a47b732)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e4dc02a59a47b732)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e4dc02a59a47b732)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e4dc02a59a47b732)]
    fn reference_e4dc02a59a47b732(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e4dc02a59a47b732"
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
                criterion::BenchmarkId::new(NATIVE_F69A7580AA580157.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f69a7580aa580157(regime);
                    bencher.iter(|| native_f69a7580aa580157(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F69A7580AA580157.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f69a7580aa580157(regime);
                    bencher.iter(|| rust_f69a7580aa580157(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F69A7580AA580157.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f69a7580aa580157(regime);
                    bencher.iter(|| reference_f69a7580aa580157(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_61919381436D9B25.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_61919381436d9b25(regime);
                    bencher.iter(|| native_61919381436d9b25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_61919381436D9B25.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_61919381436d9b25(regime);
                    bencher.iter(|| rust_61919381436d9b25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_61919381436D9B25.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_61919381436d9b25(regime);
                    bencher.iter(|| reference_61919381436d9b25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4997CE6CA2B5ACE1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4997ce6ca2b5ace1(regime);
                    bencher.iter(|| native_4997ce6ca2b5ace1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4997CE6CA2B5ACE1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4997ce6ca2b5ace1(regime);
                    bencher.iter(|| rust_4997ce6ca2b5ace1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4997CE6CA2B5ACE1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4997ce6ca2b5ace1(regime);
                    bencher.iter(|| reference_4997ce6ca2b5ace1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6688D76DD6DA4189.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6688d76dd6da4189(regime);
                    bencher.iter(|| rust_6688d76dd6da4189(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6688D76DD6DA4189.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6688d76dd6da4189(regime);
                    bencher.iter(|| reference_6688d76dd6da4189(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AD61EF2BAB7ACB70.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ad61ef2bab7acb70(regime);
                    bencher.iter(|| rust_ad61ef2bab7acb70(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AD61EF2BAB7ACB70.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ad61ef2bab7acb70(regime);
                    bencher.iter(|| reference_ad61ef2bab7acb70(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B1EF001A090CE394.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b1ef001a090ce394(regime);
                    bencher.iter(|| native_b1ef001a090ce394(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B1EF001A090CE394.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b1ef001a090ce394(regime);
                    bencher.iter(|| rust_b1ef001a090ce394(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B1EF001A090CE394.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b1ef001a090ce394(regime);
                    bencher.iter(|| reference_b1ef001a090ce394(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B1FCD01A0918CF60.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b1fcd01a0918cf60(regime);
                    bencher.iter(|| native_b1fcd01a0918cf60(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B1FCD01A0918CF60.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b1fcd01a0918cf60(regime);
                    bencher.iter(|| rust_b1fcd01a0918cf60(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B1FCD01A0918CF60.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b1fcd01a0918cf60(regime);
                    bencher.iter(|| reference_b1fcd01a0918cf60(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EB14336826090CA6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_eb14336826090ca6(regime);
                    bencher.iter(|| native_eb14336826090ca6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EB14336826090CA6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eb14336826090ca6(regime);
                    bencher.iter(|| rust_eb14336826090ca6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EB14336826090CA6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eb14336826090ca6(regime);
                    bencher.iter(|| reference_eb14336826090ca6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4369CAEE367FDE14.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4369caee367fde14(regime);
                    bencher.iter(|| native_4369caee367fde14(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4369CAEE367FDE14.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4369caee367fde14(regime);
                    bencher.iter(|| rust_4369caee367fde14(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4369CAEE367FDE14.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4369caee367fde14(regime);
                    bencher.iter(|| reference_4369caee367fde14(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BB19A3A73E9E1E80.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bb19a3a73e9e1e80(regime);
                    bencher.iter(|| native_bb19a3a73e9e1e80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BB19A3A73E9E1E80.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bb19a3a73e9e1e80(regime);
                    bencher.iter(|| rust_bb19a3a73e9e1e80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BB19A3A73E9E1E80.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bb19a3a73e9e1e80(regime);
                    bencher.iter(|| reference_bb19a3a73e9e1e80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6E1A12040E8803B2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6e1a12040e8803b2(regime);
                    bencher.iter(|| native_6e1a12040e8803b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6E1A12040E8803B2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6e1a12040e8803b2(regime);
                    bencher.iter(|| rust_6e1a12040e8803b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6E1A12040E8803B2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6e1a12040e8803b2(regime);
                    bencher.iter(|| reference_6e1a12040e8803b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6E9F878E895B813B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6e9f878e895b813b(regime);
                    bencher.iter(|| native_6e9f878e895b813b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6E9F878E895B813B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6e9f878e895b813b(regime);
                    bencher.iter(|| rust_6e9f878e895b813b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6E9F878E895B813B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6e9f878e895b813b(regime);
                    bencher.iter(|| reference_6e9f878e895b813b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A938F59C7310CD21.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a938f59c7310cd21(regime);
                    bencher.iter(|| native_a938f59c7310cd21(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A938F59C7310CD21.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a938f59c7310cd21(regime);
                    bencher.iter(|| rust_a938f59c7310cd21(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A938F59C7310CD21.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a938f59c7310cd21(regime);
                    bencher.iter(|| reference_a938f59c7310cd21(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E4DC02A59A47B732.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e4dc02a59a47b732(regime);
                    bencher.iter(|| native_e4dc02a59a47b732(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E4DC02A59A47B732.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e4dc02a59a47b732(regime);
                    bencher.iter(|| rust_e4dc02a59a47b732(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E4DC02A59A47B732.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e4dc02a59a47b732(regime);
                    bencher.iter(|| reference_e4dc02a59a47b732(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_F69A7580AA580157 , RUST_F69A7580AA580157 , REFERENCE_F69A7580AA580157 , NATIVE_61919381436D9B25 , RUST_61919381436D9B25 , REFERENCE_61919381436D9B25 , NATIVE_4997CE6CA2B5ACE1 , RUST_4997CE6CA2B5ACE1 , REFERENCE_4997CE6CA2B5ACE1 , RUST_6688D76DD6DA4189 , REFERENCE_6688D76DD6DA4189 , RUST_AD61EF2BAB7ACB70 , REFERENCE_AD61EF2BAB7ACB70 , NATIVE_B1EF001A090CE394 , RUST_B1EF001A090CE394 , REFERENCE_B1EF001A090CE394 , NATIVE_B1FCD01A0918CF60 , RUST_B1FCD01A0918CF60 , REFERENCE_B1FCD01A0918CF60 , NATIVE_EB14336826090CA6 , RUST_EB14336826090CA6 , REFERENCE_EB14336826090CA6 , NATIVE_4369CAEE367FDE14 , RUST_4369CAEE367FDE14 , REFERENCE_4369CAEE367FDE14 , NATIVE_BB19A3A73E9E1E80 , RUST_BB19A3A73E9E1E80 , REFERENCE_BB19A3A73E9E1E80 , NATIVE_6E1A12040E8803B2 , RUST_6E1A12040E8803B2 , REFERENCE_6E1A12040E8803B2 , NATIVE_6E9F878E895B813B , RUST_6E9F878E895B813B , REFERENCE_6E9F878E895B813B , NATIVE_A938F59C7310CD21 , RUST_A938F59C7310CD21 , REFERENCE_A938F59C7310CD21 , NATIVE_E4DC02A59A47B732 , RUST_E4DC02A59A47B732 , REFERENCE_E4DC02A59A47B732] , } , } ,);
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
