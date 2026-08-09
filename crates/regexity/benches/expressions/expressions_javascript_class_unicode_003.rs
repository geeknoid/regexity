//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_class_unicode_003";
regexity::regex!(Native0, "[^\\t]", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "[^\\t]", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "[^\\w]", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "[^\\w]", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "[^\\d]", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "[^\\d]", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "[^\\n]", dialect = JavaScript);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "[^\\n]", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "[^a-zA-Z0-9_$]", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "[^a-zA-Z0-9_$]", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "[>\\s]", dialect = JavaScript);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "[>\\s]", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "[\\p{Space_Separator}\\t\\n\\f\\r]",
    dialect = JavaScript
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "[\\p{Space_Separator}\\t\\n\\f\\r]", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "[\\w.+-]", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "[\\w.+-]", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "[^\\t\\n\\f\\r ]", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "[^\\t\\n\\f\\r ]", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "[\\x00-\\x08\\x0b\\x0c\\x0e-\\x1f\\x7f-\\x9f]",
    dialect = JavaScript
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "[\\x00-\\x08\\x0b\\x0c\\x0e-\\x1f\\x7f-\\x9f]",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "[\\s;]", dialect = JavaScript);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "[\\s;]", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "[\\s:]", dialect = JavaScript);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "[\\s:]", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "[\\s(]", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "[\\s(]", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "[^a-z0-9]", dialect = JavaScript);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "[^a-z0-9]", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
static ENTRIES: [support::Entry; 14usize] = [
    support::Entry {
        local: 0usize,
        index: 6006usize,
        id: "d83eebfe27004163",
        pattern: "[^\\t]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/errors/ModuleParseError.js",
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
        index: 6026usize,
        id: "d8492bfe270902a8",
        pattern: "[^\\w]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/packages/compiler-core/src/utils.ts",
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
        index: 5982usize,
        id: "d8752bfe272e3d93",
        pattern: "[^\\d]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/util/nonNumericOnlyHash.js",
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
        index: 5988usize,
        id: "d8972ffe274b2ac5",
        pattern: "[^\\n]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/utilities/replace-non-line-breaks-with-space.js",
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
        index: 6097usize,
        id: "d98059c75b974990",
        pattern: "[^a-zA-Z0-9_$]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/phases/scope.js",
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
        index: 5548usize,
        id: "d9bf6af360fe6a2c",
        pattern: "[>\\s]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-upgrade/src/codemods/template/is-safe-migration.ts",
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
        index: 5706usize,
        id: "df7b2de9e3a839f7",
        pattern: "[\\p{Space_Separator}\\t\\n\\f\\r]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-markdown/print/word.js",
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
        index: 5794usize,
        id: "ec127b54b21dedd6",
        pattern: "[\\w.+-]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/crypto/shasums-file/src/diskCache.ts",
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
        index: 6005usize,
        id: "eea77e48dd775c8d",
        pattern: "[^\\t\\n\\f\\r ]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/html/syntax.js",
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
        index: 5804usize,
        id: "f1df6f56295dcfbd",
        pattern: "[\\x00-\\x08\\x0b\\x0c\\x0e-\\x1f\\x7f-\\x9f]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/yaml.ts",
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
        index: 5733usize,
        id: "f93d9b0b5c2109bf",
        pattern: "[\\s;]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-css/print/css-declaration.js",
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
        index: 5732usize,
        id: "f9409f0b5c234662",
        pattern: "[\\s:]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/phases/1-parse/read/style.js",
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
        index: 5727usize,
        id: "f97ddb0b5c575a74",
        pattern: "[\\s(]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-js/comments/is-gap.js",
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
        index: 6067usize,
        id: "fbf209a0923fff91",
        pattern: "[^a-z0-9]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/mimeType.ts",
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
    fn setup_rust_d83eebfe27004163(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D83EEBFE27004163, GROUP_NAME, "count_rust_t_d83eebfe27004163")]
    #[bench::empty(args = (0usize), setup = setup_rust_d83eebfe27004163)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d83eebfe27004163)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d83eebfe27004163)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d83eebfe27004163)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d83eebfe27004163)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d83eebfe27004163)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d83eebfe27004163)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d83eebfe27004163)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d83eebfe27004163)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d83eebfe27004163)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d83eebfe27004163)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d83eebfe27004163)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d83eebfe27004163)]
    fn rust_d83eebfe27004163(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d83eebfe27004163"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d83eebfe27004163(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D83EEBFE27004163,
        GROUP_NAME,
        "count_rust_t_d83eebfe27004163"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d83eebfe27004163)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d83eebfe27004163)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d83eebfe27004163)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d83eebfe27004163)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d83eebfe27004163)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d83eebfe27004163)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d83eebfe27004163)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d83eebfe27004163)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d83eebfe27004163)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d83eebfe27004163)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d83eebfe27004163)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d83eebfe27004163)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d83eebfe27004163)]
    fn reference_d83eebfe27004163(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d83eebfe27004163"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d8492bfe270902a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D8492BFE270902A8,
        GROUP_NAME,
        "count_javascript_w_d8492bfe270902a8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d8492bfe270902a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d8492bfe270902a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d8492bfe270902a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d8492bfe270902a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d8492bfe270902a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d8492bfe270902a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d8492bfe270902a8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d8492bfe270902a8)]
    #[bench::space_run(args = (8usize), setup = setup_native_d8492bfe270902a8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d8492bfe270902a8)]
    #[bench::alternating(args = (10usize), setup = setup_native_d8492bfe270902a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d8492bfe270902a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d8492bfe270902a8)]
    fn native_d8492bfe270902a8(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d8492bfe270902a8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d8492bfe270902a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D8492BFE270902A8, GROUP_NAME, "count_rust_w_d8492bfe270902a8")]
    #[bench::empty(args = (0usize), setup = setup_rust_d8492bfe270902a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d8492bfe270902a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d8492bfe270902a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d8492bfe270902a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d8492bfe270902a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d8492bfe270902a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d8492bfe270902a8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d8492bfe270902a8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d8492bfe270902a8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d8492bfe270902a8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d8492bfe270902a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d8492bfe270902a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d8492bfe270902a8)]
    fn rust_d8492bfe270902a8(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d8492bfe270902a8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d8492bfe270902a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D8492BFE270902A8,
        GROUP_NAME,
        "count_rust_w_d8492bfe270902a8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d8492bfe270902a8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d8492bfe270902a8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d8492bfe270902a8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d8492bfe270902a8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d8492bfe270902a8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d8492bfe270902a8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d8492bfe270902a8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d8492bfe270902a8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d8492bfe270902a8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d8492bfe270902a8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d8492bfe270902a8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d8492bfe270902a8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d8492bfe270902a8)]
    fn reference_d8492bfe270902a8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d8492bfe270902a8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d8752bfe272e3d93(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D8752BFE272E3D93,
        GROUP_NAME,
        "count_javascript_d_d8752bfe272e3d93"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d8752bfe272e3d93)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d8752bfe272e3d93)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d8752bfe272e3d93)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d8752bfe272e3d93)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d8752bfe272e3d93)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d8752bfe272e3d93)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d8752bfe272e3d93)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d8752bfe272e3d93)]
    #[bench::space_run(args = (8usize), setup = setup_native_d8752bfe272e3d93)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d8752bfe272e3d93)]
    #[bench::alternating(args = (10usize), setup = setup_native_d8752bfe272e3d93)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d8752bfe272e3d93)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d8752bfe272e3d93)]
    fn native_d8752bfe272e3d93(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d8752bfe272e3d93"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d8752bfe272e3d93(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D8752BFE272E3D93, GROUP_NAME, "count_rust_d_d8752bfe272e3d93")]
    #[bench::empty(args = (0usize), setup = setup_rust_d8752bfe272e3d93)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d8752bfe272e3d93)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d8752bfe272e3d93)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d8752bfe272e3d93)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d8752bfe272e3d93)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d8752bfe272e3d93)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d8752bfe272e3d93)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d8752bfe272e3d93)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d8752bfe272e3d93)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d8752bfe272e3d93)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d8752bfe272e3d93)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d8752bfe272e3d93)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d8752bfe272e3d93)]
    fn rust_d8752bfe272e3d93(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d8752bfe272e3d93"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d8752bfe272e3d93(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D8752BFE272E3D93,
        GROUP_NAME,
        "count_rust_d_d8752bfe272e3d93"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d8752bfe272e3d93)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d8752bfe272e3d93)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d8752bfe272e3d93)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d8752bfe272e3d93)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d8752bfe272e3d93)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d8752bfe272e3d93)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d8752bfe272e3d93)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d8752bfe272e3d93)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d8752bfe272e3d93)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d8752bfe272e3d93)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d8752bfe272e3d93)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d8752bfe272e3d93)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d8752bfe272e3d93)]
    fn reference_d8752bfe272e3d93(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d8752bfe272e3d93"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d8972ffe274b2ac5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D8972FFE274B2AC5, GROUP_NAME, "count_rust_n_d8972ffe274b2ac5")]
    #[bench::empty(args = (0usize), setup = setup_rust_d8972ffe274b2ac5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d8972ffe274b2ac5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d8972ffe274b2ac5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d8972ffe274b2ac5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d8972ffe274b2ac5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d8972ffe274b2ac5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d8972ffe274b2ac5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d8972ffe274b2ac5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d8972ffe274b2ac5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d8972ffe274b2ac5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d8972ffe274b2ac5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d8972ffe274b2ac5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d8972ffe274b2ac5)]
    fn rust_d8972ffe274b2ac5(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d8972ffe274b2ac5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d8972ffe274b2ac5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D8972FFE274B2AC5,
        GROUP_NAME,
        "count_rust_n_d8972ffe274b2ac5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d8972ffe274b2ac5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d8972ffe274b2ac5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d8972ffe274b2ac5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d8972ffe274b2ac5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d8972ffe274b2ac5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d8972ffe274b2ac5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d8972ffe274b2ac5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d8972ffe274b2ac5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d8972ffe274b2ac5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d8972ffe274b2ac5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d8972ffe274b2ac5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d8972ffe274b2ac5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d8972ffe274b2ac5)]
    fn reference_d8972ffe274b2ac5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d8972ffe274b2ac5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d98059c75b974990(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D98059C75B974990,
        GROUP_NAME,
        "count_rust_a_za_z0_9_d98059c75b974990"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d98059c75b974990)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d98059c75b974990)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d98059c75b974990)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d98059c75b974990)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d98059c75b974990)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d98059c75b974990)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d98059c75b974990)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d98059c75b974990)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d98059c75b974990)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d98059c75b974990)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d98059c75b974990)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d98059c75b974990)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d98059c75b974990)]
    fn rust_d98059c75b974990(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d98059c75b974990"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d98059c75b974990(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D98059C75B974990,
        GROUP_NAME,
        "count_rust_a_za_z0_9_d98059c75b974990"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d98059c75b974990)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d98059c75b974990)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d98059c75b974990)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d98059c75b974990)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d98059c75b974990)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d98059c75b974990)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d98059c75b974990)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d98059c75b974990)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d98059c75b974990)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d98059c75b974990)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d98059c75b974990)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d98059c75b974990)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d98059c75b974990)]
    fn reference_d98059c75b974990(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d98059c75b974990"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d9bf6af360fe6a2c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D9BF6AF360FE6A2C,
        GROUP_NAME,
        "count_javascript_s_d9bf6af360fe6a2c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d9bf6af360fe6a2c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d9bf6af360fe6a2c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d9bf6af360fe6a2c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d9bf6af360fe6a2c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d9bf6af360fe6a2c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d9bf6af360fe6a2c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d9bf6af360fe6a2c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d9bf6af360fe6a2c)]
    #[bench::space_run(args = (8usize), setup = setup_native_d9bf6af360fe6a2c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d9bf6af360fe6a2c)]
    #[bench::alternating(args = (10usize), setup = setup_native_d9bf6af360fe6a2c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d9bf6af360fe6a2c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d9bf6af360fe6a2c)]
    fn native_d9bf6af360fe6a2c(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d9bf6af360fe6a2c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d9bf6af360fe6a2c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D9BF6AF360FE6A2C, GROUP_NAME, "count_rust_s_d9bf6af360fe6a2c")]
    #[bench::empty(args = (0usize), setup = setup_rust_d9bf6af360fe6a2c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d9bf6af360fe6a2c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d9bf6af360fe6a2c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d9bf6af360fe6a2c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d9bf6af360fe6a2c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d9bf6af360fe6a2c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d9bf6af360fe6a2c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d9bf6af360fe6a2c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d9bf6af360fe6a2c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d9bf6af360fe6a2c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d9bf6af360fe6a2c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d9bf6af360fe6a2c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d9bf6af360fe6a2c)]
    fn rust_d9bf6af360fe6a2c(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d9bf6af360fe6a2c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d9bf6af360fe6a2c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D9BF6AF360FE6A2C,
        GROUP_NAME,
        "count_rust_s_d9bf6af360fe6a2c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d9bf6af360fe6a2c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d9bf6af360fe6a2c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d9bf6af360fe6a2c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d9bf6af360fe6a2c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d9bf6af360fe6a2c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d9bf6af360fe6a2c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d9bf6af360fe6a2c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d9bf6af360fe6a2c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d9bf6af360fe6a2c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d9bf6af360fe6a2c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d9bf6af360fe6a2c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d9bf6af360fe6a2c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d9bf6af360fe6a2c)]
    fn reference_d9bf6af360fe6a2c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d9bf6af360fe6a2c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_df7b2de9e3a839f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DF7B2DE9E3A839F7,
        GROUP_NAME,
        "count_rust_p_space_separator_t_df7b2de9e3a839f7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_df7b2de9e3a839f7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_df7b2de9e3a839f7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_df7b2de9e3a839f7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_df7b2de9e3a839f7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_df7b2de9e3a839f7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_df7b2de9e3a839f7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_df7b2de9e3a839f7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_df7b2de9e3a839f7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_df7b2de9e3a839f7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_df7b2de9e3a839f7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_df7b2de9e3a839f7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_df7b2de9e3a839f7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_df7b2de9e3a839f7)]
    fn rust_df7b2de9e3a839f7(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_df7b2de9e3a839f7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_df7b2de9e3a839f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DF7B2DE9E3A839F7,
        GROUP_NAME,
        "count_rust_p_space_separator_t_df7b2de9e3a839f7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_df7b2de9e3a839f7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_df7b2de9e3a839f7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_df7b2de9e3a839f7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_df7b2de9e3a839f7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_df7b2de9e3a839f7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_df7b2de9e3a839f7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_df7b2de9e3a839f7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_df7b2de9e3a839f7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_df7b2de9e3a839f7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_df7b2de9e3a839f7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_df7b2de9e3a839f7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_df7b2de9e3a839f7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_df7b2de9e3a839f7)]
    fn reference_df7b2de9e3a839f7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_df7b2de9e3a839f7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ec127b54b21dedd6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EC127B54B21DEDD6,
        GROUP_NAME,
        "count_javascript_w_ec127b54b21dedd6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ec127b54b21dedd6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ec127b54b21dedd6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ec127b54b21dedd6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ec127b54b21dedd6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ec127b54b21dedd6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ec127b54b21dedd6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ec127b54b21dedd6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ec127b54b21dedd6)]
    #[bench::space_run(args = (8usize), setup = setup_native_ec127b54b21dedd6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ec127b54b21dedd6)]
    #[bench::alternating(args = (10usize), setup = setup_native_ec127b54b21dedd6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ec127b54b21dedd6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ec127b54b21dedd6)]
    fn native_ec127b54b21dedd6(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ec127b54b21dedd6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ec127b54b21dedd6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_EC127B54B21DEDD6, GROUP_NAME, "count_rust_w_ec127b54b21dedd6")]
    #[bench::empty(args = (0usize), setup = setup_rust_ec127b54b21dedd6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ec127b54b21dedd6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ec127b54b21dedd6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ec127b54b21dedd6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ec127b54b21dedd6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ec127b54b21dedd6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ec127b54b21dedd6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ec127b54b21dedd6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ec127b54b21dedd6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ec127b54b21dedd6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ec127b54b21dedd6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ec127b54b21dedd6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ec127b54b21dedd6)]
    fn rust_ec127b54b21dedd6(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ec127b54b21dedd6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ec127b54b21dedd6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EC127B54B21DEDD6,
        GROUP_NAME,
        "count_rust_w_ec127b54b21dedd6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ec127b54b21dedd6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ec127b54b21dedd6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ec127b54b21dedd6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ec127b54b21dedd6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ec127b54b21dedd6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ec127b54b21dedd6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ec127b54b21dedd6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ec127b54b21dedd6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ec127b54b21dedd6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ec127b54b21dedd6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ec127b54b21dedd6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ec127b54b21dedd6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ec127b54b21dedd6)]
    fn reference_ec127b54b21dedd6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ec127b54b21dedd6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eea77e48dd775c8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EEA77E48DD775C8D,
        GROUP_NAME,
        "count_rust_t_n_f_r_eea77e48dd775c8d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eea77e48dd775c8d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eea77e48dd775c8d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eea77e48dd775c8d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eea77e48dd775c8d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eea77e48dd775c8d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eea77e48dd775c8d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eea77e48dd775c8d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eea77e48dd775c8d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eea77e48dd775c8d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eea77e48dd775c8d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eea77e48dd775c8d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eea77e48dd775c8d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eea77e48dd775c8d)]
    fn rust_eea77e48dd775c8d(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eea77e48dd775c8d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eea77e48dd775c8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EEA77E48DD775C8D,
        GROUP_NAME,
        "count_rust_t_n_f_r_eea77e48dd775c8d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eea77e48dd775c8d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eea77e48dd775c8d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eea77e48dd775c8d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eea77e48dd775c8d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eea77e48dd775c8d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eea77e48dd775c8d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eea77e48dd775c8d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eea77e48dd775c8d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eea77e48dd775c8d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eea77e48dd775c8d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eea77e48dd775c8d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eea77e48dd775c8d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eea77e48dd775c8d)]
    fn reference_eea77e48dd775c8d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eea77e48dd775c8d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f1df6f56295dcfbd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F1DF6F56295DCFBD,
        GROUP_NAME,
        "count_rust_x00_x08_x0b_x0c_f1df6f56295dcfbd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f1df6f56295dcfbd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f1df6f56295dcfbd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f1df6f56295dcfbd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f1df6f56295dcfbd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f1df6f56295dcfbd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f1df6f56295dcfbd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f1df6f56295dcfbd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f1df6f56295dcfbd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f1df6f56295dcfbd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f1df6f56295dcfbd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f1df6f56295dcfbd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f1df6f56295dcfbd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f1df6f56295dcfbd)]
    fn rust_f1df6f56295dcfbd(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f1df6f56295dcfbd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f1df6f56295dcfbd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F1DF6F56295DCFBD,
        GROUP_NAME,
        "count_rust_x00_x08_x0b_x0c_f1df6f56295dcfbd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f1df6f56295dcfbd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f1df6f56295dcfbd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f1df6f56295dcfbd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f1df6f56295dcfbd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f1df6f56295dcfbd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f1df6f56295dcfbd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f1df6f56295dcfbd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f1df6f56295dcfbd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f1df6f56295dcfbd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f1df6f56295dcfbd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f1df6f56295dcfbd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f1df6f56295dcfbd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f1df6f56295dcfbd)]
    fn reference_f1df6f56295dcfbd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f1df6f56295dcfbd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f93d9b0b5c2109bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F93D9B0B5C2109BF,
        GROUP_NAME,
        "count_javascript_s_f93d9b0b5c2109bf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f93d9b0b5c2109bf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f93d9b0b5c2109bf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f93d9b0b5c2109bf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f93d9b0b5c2109bf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f93d9b0b5c2109bf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f93d9b0b5c2109bf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f93d9b0b5c2109bf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f93d9b0b5c2109bf)]
    #[bench::space_run(args = (8usize), setup = setup_native_f93d9b0b5c2109bf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f93d9b0b5c2109bf)]
    #[bench::alternating(args = (10usize), setup = setup_native_f93d9b0b5c2109bf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f93d9b0b5c2109bf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f93d9b0b5c2109bf)]
    fn native_f93d9b0b5c2109bf(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f93d9b0b5c2109bf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f93d9b0b5c2109bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F93D9B0B5C2109BF, GROUP_NAME, "count_rust_s_f93d9b0b5c2109bf")]
    #[bench::empty(args = (0usize), setup = setup_rust_f93d9b0b5c2109bf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f93d9b0b5c2109bf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f93d9b0b5c2109bf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f93d9b0b5c2109bf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f93d9b0b5c2109bf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f93d9b0b5c2109bf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f93d9b0b5c2109bf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f93d9b0b5c2109bf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f93d9b0b5c2109bf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f93d9b0b5c2109bf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f93d9b0b5c2109bf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f93d9b0b5c2109bf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f93d9b0b5c2109bf)]
    fn rust_f93d9b0b5c2109bf(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f93d9b0b5c2109bf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f93d9b0b5c2109bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F93D9B0B5C2109BF,
        GROUP_NAME,
        "count_rust_s_f93d9b0b5c2109bf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f93d9b0b5c2109bf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f93d9b0b5c2109bf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f93d9b0b5c2109bf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f93d9b0b5c2109bf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f93d9b0b5c2109bf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f93d9b0b5c2109bf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f93d9b0b5c2109bf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f93d9b0b5c2109bf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f93d9b0b5c2109bf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f93d9b0b5c2109bf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f93d9b0b5c2109bf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f93d9b0b5c2109bf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f93d9b0b5c2109bf)]
    fn reference_f93d9b0b5c2109bf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f93d9b0b5c2109bf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f9409f0b5c234662(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F9409F0B5C234662,
        GROUP_NAME,
        "count_javascript_s_f9409f0b5c234662"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f9409f0b5c234662)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f9409f0b5c234662)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f9409f0b5c234662)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f9409f0b5c234662)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f9409f0b5c234662)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f9409f0b5c234662)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f9409f0b5c234662)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f9409f0b5c234662)]
    #[bench::space_run(args = (8usize), setup = setup_native_f9409f0b5c234662)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f9409f0b5c234662)]
    #[bench::alternating(args = (10usize), setup = setup_native_f9409f0b5c234662)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f9409f0b5c234662)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f9409f0b5c234662)]
    fn native_f9409f0b5c234662(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f9409f0b5c234662"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f9409f0b5c234662(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F9409F0B5C234662, GROUP_NAME, "count_rust_s_f9409f0b5c234662")]
    #[bench::empty(args = (0usize), setup = setup_rust_f9409f0b5c234662)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f9409f0b5c234662)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f9409f0b5c234662)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f9409f0b5c234662)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f9409f0b5c234662)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f9409f0b5c234662)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f9409f0b5c234662)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f9409f0b5c234662)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f9409f0b5c234662)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f9409f0b5c234662)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f9409f0b5c234662)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f9409f0b5c234662)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f9409f0b5c234662)]
    fn rust_f9409f0b5c234662(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f9409f0b5c234662"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f9409f0b5c234662(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F9409F0B5C234662,
        GROUP_NAME,
        "count_rust_s_f9409f0b5c234662"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f9409f0b5c234662)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f9409f0b5c234662)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f9409f0b5c234662)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f9409f0b5c234662)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f9409f0b5c234662)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f9409f0b5c234662)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f9409f0b5c234662)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f9409f0b5c234662)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f9409f0b5c234662)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f9409f0b5c234662)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f9409f0b5c234662)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f9409f0b5c234662)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f9409f0b5c234662)]
    fn reference_f9409f0b5c234662(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f9409f0b5c234662"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f97ddb0b5c575a74(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F97DDB0B5C575A74,
        GROUP_NAME,
        "count_javascript_s_f97ddb0b5c575a74"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f97ddb0b5c575a74)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f97ddb0b5c575a74)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f97ddb0b5c575a74)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f97ddb0b5c575a74)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f97ddb0b5c575a74)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f97ddb0b5c575a74)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f97ddb0b5c575a74)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f97ddb0b5c575a74)]
    #[bench::space_run(args = (8usize), setup = setup_native_f97ddb0b5c575a74)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f97ddb0b5c575a74)]
    #[bench::alternating(args = (10usize), setup = setup_native_f97ddb0b5c575a74)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f97ddb0b5c575a74)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f97ddb0b5c575a74)]
    fn native_f97ddb0b5c575a74(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f97ddb0b5c575a74"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f97ddb0b5c575a74(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F97DDB0B5C575A74, GROUP_NAME, "count_rust_s_f97ddb0b5c575a74")]
    #[bench::empty(args = (0usize), setup = setup_rust_f97ddb0b5c575a74)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f97ddb0b5c575a74)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f97ddb0b5c575a74)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f97ddb0b5c575a74)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f97ddb0b5c575a74)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f97ddb0b5c575a74)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f97ddb0b5c575a74)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f97ddb0b5c575a74)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f97ddb0b5c575a74)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f97ddb0b5c575a74)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f97ddb0b5c575a74)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f97ddb0b5c575a74)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f97ddb0b5c575a74)]
    fn rust_f97ddb0b5c575a74(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f97ddb0b5c575a74"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f97ddb0b5c575a74(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F97DDB0B5C575A74,
        GROUP_NAME,
        "count_rust_s_f97ddb0b5c575a74"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f97ddb0b5c575a74)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f97ddb0b5c575a74)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f97ddb0b5c575a74)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f97ddb0b5c575a74)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f97ddb0b5c575a74)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f97ddb0b5c575a74)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f97ddb0b5c575a74)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f97ddb0b5c575a74)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f97ddb0b5c575a74)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f97ddb0b5c575a74)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f97ddb0b5c575a74)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f97ddb0b5c575a74)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f97ddb0b5c575a74)]
    fn reference_f97ddb0b5c575a74(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f97ddb0b5c575a74"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fbf209a0923fff91(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FBF209A0923FFF91,
        GROUP_NAME,
        "count_rust_a_z0_9_fbf209a0923fff91"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fbf209a0923fff91)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fbf209a0923fff91)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fbf209a0923fff91)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fbf209a0923fff91)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fbf209a0923fff91)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fbf209a0923fff91)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fbf209a0923fff91)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fbf209a0923fff91)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fbf209a0923fff91)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fbf209a0923fff91)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fbf209a0923fff91)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fbf209a0923fff91)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fbf209a0923fff91)]
    fn rust_fbf209a0923fff91(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fbf209a0923fff91"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fbf209a0923fff91(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FBF209A0923FFF91,
        GROUP_NAME,
        "count_rust_a_z0_9_fbf209a0923fff91"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fbf209a0923fff91)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fbf209a0923fff91)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fbf209a0923fff91)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fbf209a0923fff91)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fbf209a0923fff91)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fbf209a0923fff91)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fbf209a0923fff91)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fbf209a0923fff91)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fbf209a0923fff91)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fbf209a0923fff91)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fbf209a0923fff91)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fbf209a0923fff91)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fbf209a0923fff91)]
    fn reference_fbf209a0923fff91(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fbf209a0923fff91"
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
                criterion::BenchmarkId::new(RUST_D83EEBFE27004163.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d83eebfe27004163(regime);
                    bencher.iter(|| rust_d83eebfe27004163(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D83EEBFE27004163.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d83eebfe27004163(regime);
                    bencher.iter(|| reference_d83eebfe27004163(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D8492BFE270902A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d8492bfe270902a8(regime);
                    bencher.iter(|| native_d8492bfe270902a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D8492BFE270902A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d8492bfe270902a8(regime);
                    bencher.iter(|| rust_d8492bfe270902a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D8492BFE270902A8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d8492bfe270902a8(regime);
                    bencher.iter(|| reference_d8492bfe270902a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D8752BFE272E3D93.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d8752bfe272e3d93(regime);
                    bencher.iter(|| native_d8752bfe272e3d93(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D8752BFE272E3D93.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d8752bfe272e3d93(regime);
                    bencher.iter(|| rust_d8752bfe272e3d93(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D8752BFE272E3D93.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d8752bfe272e3d93(regime);
                    bencher.iter(|| reference_d8752bfe272e3d93(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D8972FFE274B2AC5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d8972ffe274b2ac5(regime);
                    bencher.iter(|| rust_d8972ffe274b2ac5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D8972FFE274B2AC5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d8972ffe274b2ac5(regime);
                    bencher.iter(|| reference_d8972ffe274b2ac5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D98059C75B974990.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d98059c75b974990(regime);
                    bencher.iter(|| rust_d98059c75b974990(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D98059C75B974990.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d98059c75b974990(regime);
                    bencher.iter(|| reference_d98059c75b974990(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D9BF6AF360FE6A2C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d9bf6af360fe6a2c(regime);
                    bencher.iter(|| native_d9bf6af360fe6a2c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D9BF6AF360FE6A2C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d9bf6af360fe6a2c(regime);
                    bencher.iter(|| rust_d9bf6af360fe6a2c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D9BF6AF360FE6A2C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d9bf6af360fe6a2c(regime);
                    bencher.iter(|| reference_d9bf6af360fe6a2c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DF7B2DE9E3A839F7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_df7b2de9e3a839f7(regime);
                    bencher.iter(|| rust_df7b2de9e3a839f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DF7B2DE9E3A839F7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_df7b2de9e3a839f7(regime);
                    bencher.iter(|| reference_df7b2de9e3a839f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EC127B54B21DEDD6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ec127b54b21dedd6(regime);
                    bencher.iter(|| native_ec127b54b21dedd6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EC127B54B21DEDD6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ec127b54b21dedd6(regime);
                    bencher.iter(|| rust_ec127b54b21dedd6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EC127B54B21DEDD6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ec127b54b21dedd6(regime);
                    bencher.iter(|| reference_ec127b54b21dedd6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EEA77E48DD775C8D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eea77e48dd775c8d(regime);
                    bencher.iter(|| rust_eea77e48dd775c8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EEA77E48DD775C8D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eea77e48dd775c8d(regime);
                    bencher.iter(|| reference_eea77e48dd775c8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F1DF6F56295DCFBD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f1df6f56295dcfbd(regime);
                    bencher.iter(|| rust_f1df6f56295dcfbd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F1DF6F56295DCFBD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f1df6f56295dcfbd(regime);
                    bencher.iter(|| reference_f1df6f56295dcfbd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F93D9B0B5C2109BF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f93d9b0b5c2109bf(regime);
                    bencher.iter(|| native_f93d9b0b5c2109bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F93D9B0B5C2109BF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f93d9b0b5c2109bf(regime);
                    bencher.iter(|| rust_f93d9b0b5c2109bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F93D9B0B5C2109BF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f93d9b0b5c2109bf(regime);
                    bencher.iter(|| reference_f93d9b0b5c2109bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F9409F0B5C234662.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f9409f0b5c234662(regime);
                    bencher.iter(|| native_f9409f0b5c234662(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F9409F0B5C234662.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f9409f0b5c234662(regime);
                    bencher.iter(|| rust_f9409f0b5c234662(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F9409F0B5C234662.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f9409f0b5c234662(regime);
                    bencher.iter(|| reference_f9409f0b5c234662(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F97DDB0B5C575A74.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f97ddb0b5c575a74(regime);
                    bencher.iter(|| native_f97ddb0b5c575a74(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F97DDB0B5C575A74.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f97ddb0b5c575a74(regime);
                    bencher.iter(|| rust_f97ddb0b5c575a74(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F97DDB0B5C575A74.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f97ddb0b5c575a74(regime);
                    bencher.iter(|| reference_f97ddb0b5c575a74(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FBF209A0923FFF91.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fbf209a0923fff91(regime);
                    bencher.iter(|| rust_fbf209a0923fff91(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FBF209A0923FFF91.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fbf209a0923fff91(regime);
                    bencher.iter(|| reference_fbf209a0923fff91(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_D83EEBFE27004163 , REFERENCE_D83EEBFE27004163 , NATIVE_D8492BFE270902A8 , RUST_D8492BFE270902A8 , REFERENCE_D8492BFE270902A8 , NATIVE_D8752BFE272E3D93 , RUST_D8752BFE272E3D93 , REFERENCE_D8752BFE272E3D93 , RUST_D8972FFE274B2AC5 , REFERENCE_D8972FFE274B2AC5 , RUST_D98059C75B974990 , REFERENCE_D98059C75B974990 , NATIVE_D9BF6AF360FE6A2C , RUST_D9BF6AF360FE6A2C , REFERENCE_D9BF6AF360FE6A2C , RUST_DF7B2DE9E3A839F7 , REFERENCE_DF7B2DE9E3A839F7 , NATIVE_EC127B54B21DEDD6 , RUST_EC127B54B21DEDD6 , REFERENCE_EC127B54B21DEDD6 , RUST_EEA77E48DD775C8D , REFERENCE_EEA77E48DD775C8D , RUST_F1DF6F56295DCFBD , REFERENCE_F1DF6F56295DCFBD , NATIVE_F93D9B0B5C2109BF , RUST_F93D9B0B5C2109BF , REFERENCE_F93D9B0B5C2109BF , NATIVE_F9409F0B5C234662 , RUST_F9409F0B5C234662 , REFERENCE_F9409F0B5C234662 , NATIVE_F97DDB0B5C575A74 , RUST_F97DDB0B5C575A74 , REFERENCE_F97DDB0B5C575A74 , RUST_FBF209A0923FFF91 , REFERENCE_FBF209A0923FFF91] , } , } ,);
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
