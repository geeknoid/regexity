//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_atomic_000";
regexity::regex!(
    Native0,
    "(^[0-9-.])|[\\^$@%&#?!|()[\\]{}^*+~;]",
    dialect = JavaScript
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Native1,
    "[ !\"#$%&'()*+,./:;<=>?@[\\\\\\]^`{|}~\\-]",
    dialect = JavaScript
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Native2,
    "[ !\"#$%&'()*+,./:;<=>?@[\\\\\\]^`{|}~]",
    dialect = JavaScript
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Native3, "[$()*+.?[\\\\\\]^{|}]", dialect = JavaScript);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Native4, "[$()*+\\-./?[\\\\\\]^{|}]", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Native5, "[*+?^${}()|[\\]\\\\]", dialect = JavaScript);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Native6, "[-/\\\\^$*+?.()|[\\]{}]", dialect = JavaScript);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Native7, "[-[\\]\\\\/{}()*+?.^$|]", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Native8, "[-[\\]{}()*+?.\\\\^$|]", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Native9, "[.*+?^${}()|[\\]\\\\]", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Native10,
    "[.*+?^=!:${}()|[\\]\\/\\\\]",
    dialect = JavaScript
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Native11, "[\\\\^$*+?.()|[\\]{}]", dialect = JavaScript);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Native12, "[\\\\^$.*+?()[\\]{}|]", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Native13, "[\\s([=%&*+-/<>^|,?:;]", dialect = JavaScript);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Native14,
    "[\\u0000-\\u001F\"#$%&*+,:;<=>?[\\]^`{|}\\u007F]",
    dialect = JavaScript
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Native15,
    "^(?:<'?[a-z-]+'?>|\\[[^[\\]]*\\])[#?*+]?$",
    dialect = JavaScript
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Native16,
    "^[-\\w\\\\[\\](){} \\t\\r\\n\\v\\f!@#$%^&*+=/~`.><?,'\"|:;]*$",
    dialect = JavaScript
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
static ENTRIES: [support::Entry; 17usize] = [
    support::Entry {
        local: 0usize,
        index: 2898usize,
        id: "d2776fbd8d02534e",
        pattern: "(^[0-9-.])|[\\^$@%&#?!|()[\\]{}^*+~;]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/phases/patterns.js",
        dialect: "javascript",
        native: Some(native_count_0),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (^[0-9-.])|[\\^$@%&#?!|()[\\]{}^*+~;]\n               ^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 1usize,
        index: 5285usize,
        id: "6d60569284dfebec",
        pattern: "[ !\"#$%&'()*+,./:;<=>?@[\\\\\\]^`{|}~\\-]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/packages/compiler-sfc/src/script/utils.ts",
        dialect: "javascript",
        native: Some(native_count_1),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    [ !\"#$%&'()*+,./:;<=>?@[\\\\\\]^`{|}~\\-]\n    ^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 2usize,
        index: 5286usize,
        id: "1a2bf42711c6bc01",
        pattern: "[ !\"#$%&'()*+,./:;<=>?@[\\\\\\]^`{|}~]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/packages/shared/src/escapeHtml.ts",
        dialect: "javascript",
        native: Some(native_count_2),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    [ !\"#$%&'()*+,./:;<=>?@[\\\\\\]^`{|}~]\n    ^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 3usize,
        index: 5348usize,
        id: "4af9b6f05b7fb730",
        pattern: "[$()*+.?[\\\\\\]^{|}]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/jest-regex-util/src/index.ts",
        dialect: "javascript",
        native: Some(native_count_3),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    [$()*+.?[\\\\\\]^{|}]\n    ^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 4usize,
        index: 5349usize,
        id: "051f305d00419e02",
        pattern: "[$()*+\\-./?[\\\\\\]^{|}]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/util/globUtils.js",
        dialect: "javascript",
        native: Some(native_count_4),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    [$()*+\\-./?[\\\\\\]^{|}]\n    ^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 5usize,
        index: 5400usize,
        id: "e54039613d0dd83c",
        pattern: "[*+?^${}()|[\\]\\\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/integrations/vercel/src/lib/redirects.ts",
        dialect: "javascript",
        native: Some(native_count_5),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    [*+?^${}()|[\\]\\\\]\n    ^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 6usize,
        index: 5429usize,
        id: "56bf6821ea6a3a52",
        pattern: "[-/\\\\^$*+?.()|[\\]{}]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/rolldown.dts.config.ts",
        dialect: "javascript",
        native: Some(native_count_6),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    [-/\\\\^$*+?.()|[\\]{}]\n    ^^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 7usize,
        index: 5431usize,
        id: "4269444ae65d5e6a",
        pattern: "[-[\\]\\\\/{}()*+?.^$|]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/dependencies/ContextDependencyHelpers.js",
        dialect: "javascript",
        native: Some(native_count_7),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    [-[\\]\\\\/{}()*+?.^$|]\n    ^^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 8usize,
        index: 5432usize,
        id: "07cb148e1bba1aa9",
        pattern: "[-[\\]{}()*+?.\\\\^$|]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/logging/createConsoleLogger.js",
        dialect: "javascript",
        native: Some(native_count_8),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    [-[\\]{}()*+?.\\\\^$|]\n    ^^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 9usize,
        index: 5453usize,
        id: "9be2b4ee02707366",
        pattern: "[.*+?^${}()|[\\]\\\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/stringUtils.ts",
        dialect: "javascript",
        native: Some(native_count_9),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    [.*+?^${}()|[\\]\\\\]\n    ^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 10usize,
        index: 5454usize,
        id: "716739999ea7a4d5",
        pattern: "[.*+?^=!:${}()|[\\]\\/\\\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/lodash/lodash/blob/a666ba591064c8011988275790ad7d625279f09c/perf/perf.js",
        dialect: "javascript",
        native: Some(native_count_10),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    [.*+?^=!:${}()|[\\]\\/\\\\]\n    ^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 11usize,
        index: 5670usize,
        id: "bea089eccfb85dee",
        pattern: "[\\\\^$*+?.()|[\\]{}]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/vite-plugin-config-alias/index.ts",
        dialect: "javascript",
        native: Some(native_count_11),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    [\\\\^$*+?.()|[\\]{}]\n    ^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 12usize,
        index: 5671usize,
        id: "fa917b011fb2b20a",
        pattern: "[\\\\^$.*+?()[\\]{}|]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/lodash/lodash/blob/a666ba591064c8011988275790ad7d625279f09c/lodash.js",
        dialect: "javascript",
        native: Some(native_count_12),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    [\\\\^$.*+?()[\\]{}|]\n    ^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 13usize,
        index: 5726usize,
        id: "7456accec7275382",
        pattern: "[\\s([=%&*+-/<>^|,?:;]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/rollup/rollup/blob/34b8b924c815ec9413d7821f6fd54cc615584a51/src/ast/nodes/UnaryExpression.ts",
        dialect: "javascript",
        native: Some(native_count_13),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    [\\s([=%&*+-/<>^|,?:;]\n    ^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 14usize,
        index: 5769usize,
        id: "6eb75411d23f15cb",
        pattern: "[\\u0000-\\u001F\"#$%&*+,:;<=>?[\\]^`{|}\\u007F]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/rollup/rollup/blob/34b8b924c815ec9413d7821f6fd54cc615584a51/src/utils/sanitizeFileName.ts",
        dialect: "javascript",
        native: Some(native_count_14),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    [\\u0000-\\u001F\"#$%&*+,:;<=>?[\\]^`{|}\\u007F]\n    ^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 15usize,
        index: 9075usize,
        id: "2ba6a6abb1b3e6cf",
        pattern: "^(?:<'?[a-z-]+'?>|\\[[^[\\]]*\\])[#?*+]?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/tooling/generate-css-data.js",
        dialect: "javascript",
        native: Some(native_count_15),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ^(?:<'?[a-z-]+'?>|\\[[^[\\]]*\\])[#?*+]?$\n                        ^^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 16usize,
        index: 10999usize,
        id: "4267159af6f2b871",
        pattern: "^[-\\w\\\\[\\](){} \\t\\r\\n\\v\\f!@#$%^&*+=/~`.><?,'\"|:;]*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/prefer-regex-literals.js",
        dialect: "javascript",
        native: Some(native_count_16),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ^[-\\w\\\\[\\](){} \\t\\r\\n\\v\\f!@#$%^&*+=/~`.><?,'\"|:;]*$\n     ^^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
];
mod measurements {
    use super::*;
    fn setup_native_d2776fbd8d02534e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D2776FBD8D02534E,
        GROUP_NAME,
        "count_javascript_0_9_d2776fbd8d02534e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d2776fbd8d02534e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d2776fbd8d02534e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d2776fbd8d02534e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d2776fbd8d02534e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d2776fbd8d02534e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d2776fbd8d02534e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d2776fbd8d02534e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d2776fbd8d02534e)]
    #[bench::space_run(args = (8usize), setup = setup_native_d2776fbd8d02534e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d2776fbd8d02534e)]
    #[bench::alternating(args = (10usize), setup = setup_native_d2776fbd8d02534e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d2776fbd8d02534e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d2776fbd8d02534e)]
    fn native_d2776fbd8d02534e(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d2776fbd8d02534e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6d60569284dfebec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6D60569284DFEBEC,
        GROUP_NAME,
        "count_javascript_pattern_6d60569284dfebec"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6d60569284dfebec)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6d60569284dfebec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6d60569284dfebec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6d60569284dfebec)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6d60569284dfebec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6d60569284dfebec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6d60569284dfebec)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6d60569284dfebec)]
    #[bench::space_run(args = (8usize), setup = setup_native_6d60569284dfebec)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6d60569284dfebec)]
    #[bench::alternating(args = (10usize), setup = setup_native_6d60569284dfebec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6d60569284dfebec)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6d60569284dfebec)]
    fn native_6d60569284dfebec(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6d60569284dfebec"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1a2bf42711c6bc01(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1A2BF42711C6BC01,
        GROUP_NAME,
        "count_javascript_pattern_1a2bf42711c6bc01"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1a2bf42711c6bc01)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1a2bf42711c6bc01)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1a2bf42711c6bc01)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1a2bf42711c6bc01)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1a2bf42711c6bc01)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1a2bf42711c6bc01)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1a2bf42711c6bc01)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1a2bf42711c6bc01)]
    #[bench::space_run(args = (8usize), setup = setup_native_1a2bf42711c6bc01)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1a2bf42711c6bc01)]
    #[bench::alternating(args = (10usize), setup = setup_native_1a2bf42711c6bc01)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1a2bf42711c6bc01)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1a2bf42711c6bc01)]
    fn native_1a2bf42711c6bc01(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1a2bf42711c6bc01"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4af9b6f05b7fb730(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4AF9B6F05B7FB730,
        GROUP_NAME,
        "count_javascript_pattern_4af9b6f05b7fb730"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4af9b6f05b7fb730)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4af9b6f05b7fb730)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4af9b6f05b7fb730)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4af9b6f05b7fb730)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4af9b6f05b7fb730)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4af9b6f05b7fb730)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4af9b6f05b7fb730)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4af9b6f05b7fb730)]
    #[bench::space_run(args = (8usize), setup = setup_native_4af9b6f05b7fb730)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4af9b6f05b7fb730)]
    #[bench::alternating(args = (10usize), setup = setup_native_4af9b6f05b7fb730)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4af9b6f05b7fb730)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4af9b6f05b7fb730)]
    fn native_4af9b6f05b7fb730(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4af9b6f05b7fb730"
        );
        std::hint::black_box(result)
    }
    fn setup_native_051f305d00419e02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_051F305D00419E02,
        GROUP_NAME,
        "count_javascript_pattern_051f305d00419e02"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_051f305d00419e02)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_051f305d00419e02)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_051f305d00419e02)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_051f305d00419e02)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_051f305d00419e02)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_051f305d00419e02)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_051f305d00419e02)]
    #[bench::zero_run(args = (7usize), setup = setup_native_051f305d00419e02)]
    #[bench::space_run(args = (8usize), setup = setup_native_051f305d00419e02)]
    #[bench::newline_run(args = (9usize), setup = setup_native_051f305d00419e02)]
    #[bench::alternating(args = (10usize), setup = setup_native_051f305d00419e02)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_051f305d00419e02)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_051f305d00419e02)]
    fn native_051f305d00419e02(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_051f305d00419e02"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e54039613d0dd83c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E54039613D0DD83C,
        GROUP_NAME,
        "count_javascript_pattern_e54039613d0dd83c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e54039613d0dd83c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e54039613d0dd83c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e54039613d0dd83c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e54039613d0dd83c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e54039613d0dd83c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e54039613d0dd83c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e54039613d0dd83c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e54039613d0dd83c)]
    #[bench::space_run(args = (8usize), setup = setup_native_e54039613d0dd83c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e54039613d0dd83c)]
    #[bench::alternating(args = (10usize), setup = setup_native_e54039613d0dd83c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e54039613d0dd83c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e54039613d0dd83c)]
    fn native_e54039613d0dd83c(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e54039613d0dd83c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_56bf6821ea6a3a52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_56BF6821EA6A3A52,
        GROUP_NAME,
        "count_javascript_pattern_56bf6821ea6a3a52"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_56bf6821ea6a3a52)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_56bf6821ea6a3a52)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_56bf6821ea6a3a52)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_56bf6821ea6a3a52)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_56bf6821ea6a3a52)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_56bf6821ea6a3a52)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_56bf6821ea6a3a52)]
    #[bench::zero_run(args = (7usize), setup = setup_native_56bf6821ea6a3a52)]
    #[bench::space_run(args = (8usize), setup = setup_native_56bf6821ea6a3a52)]
    #[bench::newline_run(args = (9usize), setup = setup_native_56bf6821ea6a3a52)]
    #[bench::alternating(args = (10usize), setup = setup_native_56bf6821ea6a3a52)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_56bf6821ea6a3a52)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_56bf6821ea6a3a52)]
    fn native_56bf6821ea6a3a52(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_56bf6821ea6a3a52"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4269444ae65d5e6a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4269444AE65D5E6A,
        GROUP_NAME,
        "count_javascript_pattern_4269444ae65d5e6a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4269444ae65d5e6a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4269444ae65d5e6a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4269444ae65d5e6a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4269444ae65d5e6a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4269444ae65d5e6a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4269444ae65d5e6a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4269444ae65d5e6a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4269444ae65d5e6a)]
    #[bench::space_run(args = (8usize), setup = setup_native_4269444ae65d5e6a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4269444ae65d5e6a)]
    #[bench::alternating(args = (10usize), setup = setup_native_4269444ae65d5e6a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4269444ae65d5e6a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4269444ae65d5e6a)]
    fn native_4269444ae65d5e6a(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4269444ae65d5e6a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_07cb148e1bba1aa9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_07CB148E1BBA1AA9,
        GROUP_NAME,
        "count_javascript_pattern_07cb148e1bba1aa9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_07cb148e1bba1aa9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_07cb148e1bba1aa9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_07cb148e1bba1aa9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_07cb148e1bba1aa9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_07cb148e1bba1aa9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_07cb148e1bba1aa9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_07cb148e1bba1aa9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_07cb148e1bba1aa9)]
    #[bench::space_run(args = (8usize), setup = setup_native_07cb148e1bba1aa9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_07cb148e1bba1aa9)]
    #[bench::alternating(args = (10usize), setup = setup_native_07cb148e1bba1aa9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_07cb148e1bba1aa9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_07cb148e1bba1aa9)]
    fn native_07cb148e1bba1aa9(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_07cb148e1bba1aa9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9be2b4ee02707366(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9BE2B4EE02707366,
        GROUP_NAME,
        "count_javascript_pattern_9be2b4ee02707366"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9be2b4ee02707366)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9be2b4ee02707366)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9be2b4ee02707366)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9be2b4ee02707366)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9be2b4ee02707366)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9be2b4ee02707366)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9be2b4ee02707366)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9be2b4ee02707366)]
    #[bench::space_run(args = (8usize), setup = setup_native_9be2b4ee02707366)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9be2b4ee02707366)]
    #[bench::alternating(args = (10usize), setup = setup_native_9be2b4ee02707366)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9be2b4ee02707366)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9be2b4ee02707366)]
    fn native_9be2b4ee02707366(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9be2b4ee02707366"
        );
        std::hint::black_box(result)
    }
    fn setup_native_716739999ea7a4d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_716739999EA7A4D5,
        GROUP_NAME,
        "count_javascript_pattern_716739999ea7a4d5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_716739999ea7a4d5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_716739999ea7a4d5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_716739999ea7a4d5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_716739999ea7a4d5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_716739999ea7a4d5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_716739999ea7a4d5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_716739999ea7a4d5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_716739999ea7a4d5)]
    #[bench::space_run(args = (8usize), setup = setup_native_716739999ea7a4d5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_716739999ea7a4d5)]
    #[bench::alternating(args = (10usize), setup = setup_native_716739999ea7a4d5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_716739999ea7a4d5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_716739999ea7a4d5)]
    fn native_716739999ea7a4d5(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_716739999ea7a4d5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bea089eccfb85dee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BEA089ECCFB85DEE,
        GROUP_NAME,
        "count_javascript_pattern_bea089eccfb85dee"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bea089eccfb85dee)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bea089eccfb85dee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bea089eccfb85dee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bea089eccfb85dee)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bea089eccfb85dee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bea089eccfb85dee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bea089eccfb85dee)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bea089eccfb85dee)]
    #[bench::space_run(args = (8usize), setup = setup_native_bea089eccfb85dee)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bea089eccfb85dee)]
    #[bench::alternating(args = (10usize), setup = setup_native_bea089eccfb85dee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bea089eccfb85dee)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bea089eccfb85dee)]
    fn native_bea089eccfb85dee(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bea089eccfb85dee"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fa917b011fb2b20a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FA917B011FB2B20A,
        GROUP_NAME,
        "count_javascript_pattern_fa917b011fb2b20a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fa917b011fb2b20a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fa917b011fb2b20a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fa917b011fb2b20a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fa917b011fb2b20a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fa917b011fb2b20a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fa917b011fb2b20a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fa917b011fb2b20a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fa917b011fb2b20a)]
    #[bench::space_run(args = (8usize), setup = setup_native_fa917b011fb2b20a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fa917b011fb2b20a)]
    #[bench::alternating(args = (10usize), setup = setup_native_fa917b011fb2b20a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fa917b011fb2b20a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fa917b011fb2b20a)]
    fn native_fa917b011fb2b20a(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fa917b011fb2b20a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7456accec7275382(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7456ACCEC7275382,
        GROUP_NAME,
        "count_javascript_s_7456accec7275382"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7456accec7275382)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7456accec7275382)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7456accec7275382)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7456accec7275382)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7456accec7275382)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7456accec7275382)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7456accec7275382)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7456accec7275382)]
    #[bench::space_run(args = (8usize), setup = setup_native_7456accec7275382)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7456accec7275382)]
    #[bench::alternating(args = (10usize), setup = setup_native_7456accec7275382)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7456accec7275382)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7456accec7275382)]
    fn native_7456accec7275382(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7456accec7275382"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6eb75411d23f15cb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6EB75411D23F15CB,
        GROUP_NAME,
        "count_javascript_u0000_u001f_u007f_6eb75411d23f15cb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6eb75411d23f15cb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6eb75411d23f15cb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6eb75411d23f15cb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6eb75411d23f15cb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6eb75411d23f15cb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6eb75411d23f15cb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6eb75411d23f15cb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6eb75411d23f15cb)]
    #[bench::space_run(args = (8usize), setup = setup_native_6eb75411d23f15cb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6eb75411d23f15cb)]
    #[bench::alternating(args = (10usize), setup = setup_native_6eb75411d23f15cb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6eb75411d23f15cb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6eb75411d23f15cb)]
    fn native_6eb75411d23f15cb(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6eb75411d23f15cb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2ba6a6abb1b3e6cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2BA6A6ABB1B3E6CF,
        GROUP_NAME,
        "count_javascript_a_z_2ba6a6abb1b3e6cf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2ba6a6abb1b3e6cf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2ba6a6abb1b3e6cf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2ba6a6abb1b3e6cf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2ba6a6abb1b3e6cf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2ba6a6abb1b3e6cf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2ba6a6abb1b3e6cf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2ba6a6abb1b3e6cf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2ba6a6abb1b3e6cf)]
    #[bench::space_run(args = (8usize), setup = setup_native_2ba6a6abb1b3e6cf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2ba6a6abb1b3e6cf)]
    #[bench::alternating(args = (10usize), setup = setup_native_2ba6a6abb1b3e6cf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2ba6a6abb1b3e6cf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2ba6a6abb1b3e6cf)]
    fn native_2ba6a6abb1b3e6cf(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2ba6a6abb1b3e6cf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4267159af6f2b871(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4267159AF6F2B871,
        GROUP_NAME,
        "count_javascript_w_t_r_n_4267159af6f2b871"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4267159af6f2b871)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4267159af6f2b871)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4267159af6f2b871)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4267159af6f2b871)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4267159af6f2b871)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4267159af6f2b871)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4267159af6f2b871)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4267159af6f2b871)]
    #[bench::space_run(args = (8usize), setup = setup_native_4267159af6f2b871)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4267159af6f2b871)]
    #[bench::alternating(args = (10usize), setup = setup_native_4267159af6f2b871)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4267159af6f2b871)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4267159af6f2b871)]
    fn native_4267159af6f2b871(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4267159af6f2b871"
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
                criterion::BenchmarkId::new(NATIVE_D2776FBD8D02534E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d2776fbd8d02534e(regime);
                    bencher.iter(|| native_d2776fbd8d02534e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6D60569284DFEBEC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6d60569284dfebec(regime);
                    bencher.iter(|| native_6d60569284dfebec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1A2BF42711C6BC01.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1a2bf42711c6bc01(regime);
                    bencher.iter(|| native_1a2bf42711c6bc01(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4AF9B6F05B7FB730.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4af9b6f05b7fb730(regime);
                    bencher.iter(|| native_4af9b6f05b7fb730(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_051F305D00419E02.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_051f305d00419e02(regime);
                    bencher.iter(|| native_051f305d00419e02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E54039613D0DD83C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e54039613d0dd83c(regime);
                    bencher.iter(|| native_e54039613d0dd83c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_56BF6821EA6A3A52.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_56bf6821ea6a3a52(regime);
                    bencher.iter(|| native_56bf6821ea6a3a52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4269444AE65D5E6A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4269444ae65d5e6a(regime);
                    bencher.iter(|| native_4269444ae65d5e6a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_07CB148E1BBA1AA9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_07cb148e1bba1aa9(regime);
                    bencher.iter(|| native_07cb148e1bba1aa9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9BE2B4EE02707366.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9be2b4ee02707366(regime);
                    bencher.iter(|| native_9be2b4ee02707366(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_716739999EA7A4D5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_716739999ea7a4d5(regime);
                    bencher.iter(|| native_716739999ea7a4d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BEA089ECCFB85DEE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bea089eccfb85dee(regime);
                    bencher.iter(|| native_bea089eccfb85dee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FA917B011FB2B20A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fa917b011fb2b20a(regime);
                    bencher.iter(|| native_fa917b011fb2b20a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7456ACCEC7275382.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7456accec7275382(regime);
                    bencher.iter(|| native_7456accec7275382(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6EB75411D23F15CB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6eb75411d23f15cb(regime);
                    bencher.iter(|| native_6eb75411d23f15cb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2BA6A6ABB1B3E6CF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2ba6a6abb1b3e6cf(regime);
                    bencher.iter(|| native_2ba6a6abb1b3e6cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4267159AF6F2B871.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4267159af6f2b871(regime);
                    bencher.iter(|| native_4267159af6f2b871(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_D2776FBD8D02534E , NATIVE_6D60569284DFEBEC , NATIVE_1A2BF42711C6BC01 , NATIVE_4AF9B6F05B7FB730 , NATIVE_051F305D00419E02 , NATIVE_E54039613D0DD83C , NATIVE_56BF6821EA6A3A52 , NATIVE_4269444AE65D5E6A , NATIVE_07CB148E1BBA1AA9 , NATIVE_9BE2B4EE02707366 , NATIVE_716739999EA7A4D5 , NATIVE_BEA089ECCFB85DEE , NATIVE_FA917B011FB2B20A , NATIVE_7456ACCEC7275382 , NATIVE_6EB75411D23F15CB , NATIVE_2BA6A6ABB1B3E6CF , NATIVE_4267159AF6F2B871] , } , } ,);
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
