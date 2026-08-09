//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_repeat_unicode_anchored_014";
regexity::regex!(Native0, "\\/\\/.*$", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "\\/\\/.*$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "#[^\\n\\r]*$", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "#[^\\n\\r]*$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "\\nSource:.*$", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "\\nSource:.*$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "-\\*.*$", dialect = JavaScript);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "-\\*.*$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, ";\\s*$", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, ";\\s*$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "\\.\\s*$", dialect = JavaScript);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "\\.\\s*$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "@.*$", dialect = JavaScript);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "@.*$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "\\..*$", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "\\..*$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "variant\\s*[:=]\\s*\\{?['\"`]$",
    dialect = JavaScript
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "variant\\s*[:=]\\s*\\{?['\"`]$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "\\/\\*\\*\\s*[#@]__KEEP__\\s*\\*\\/\\s*$",
    dialect = JavaScript
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "\\/\\*\\*\\s*[#@]__KEEP__\\s*\\*\\/\\s*$",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "\\([^)]*\\)$", dialect = JavaScript);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "\\([^)]*\\)$", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "@.*:registry$", dialect = JavaScript);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "@.*:registry$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "ClientRouter\\.astro.*\\.ts$",
    dialect = JavaScript
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "ClientRouter\\.astro.*\\.ts$", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "\\?\\s*\\)\\s*$", dialect = JavaScript);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "\\?\\s*\\)\\s*$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "\\/\\*#\\s*sourceMappingURL=[^*]*\\*\\/\\s*$",
    dialect = JavaScript
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "\\/\\*#\\s*sourceMappingURL=[^*]*\\*\\/\\s*$",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, ":\\s?$", dialect = JavaScript);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, ":\\s?$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "<\\/?astro-slot\\b[^>]*>", dialect = JavaScript);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "<\\/?astro-slot\\b[^>]*>", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "<\\/?astro-static-slot\\b[^>]*>",
    dialect = JavaScript
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "<\\/?astro-static-slot\\b[^>]*>", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "\\.modules?\\.[^.]+$", dialect = JavaScript);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "\\.modules?\\.[^.]+$", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
static ENTRIES: [support::Entry; 19usize] = [
    support::Entry {
        local: 0usize,
        index: 6871usize,
        id: "4f86f0b4037ac0e7",
        pattern: "\\/\\/.*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/TypeScript/blob/5739027c9a7df24e27123f453a50c011b37717b6/Herebyfile.mjs",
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
        index: 326usize,
        id: "6c4ec26a38cace74",
        pattern: "#[^\\n\\r]*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-js/embed/graphql.js",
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
        index: 8075usize,
        id: "94f6690fdd768ebc",
        pattern: "\\nSource:.*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/language-tools/language-server/src/plugins/yaml.ts",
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
        index: 3379usize,
        id: "b3e3755c4e257f7a",
        pattern: "-\\*.*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/tailwindcss/src/utilities.ts",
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
        index: 4194usize,
        id: "ba81e3f4f263ad0d",
        pattern: ";\\s*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/nodes/core/NodeBuilder.js",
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
        index: 6706usize,
        id: "d4b08d3a07f01258",
        pattern: "\\.\\s*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/utils/changelog.js",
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
        index: 4541usize,
        id: "e83c269583faa8bd",
        pattern: "@.*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/cli/add/index.ts",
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
        index: 6665usize,
        id: "ea0040a35d6dd5cd",
        pattern: "\\..*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/core/messages/runtime.ts",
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
        index: 13880usize,
        id: "873bc0b72114c4f4",
        pattern: "variant\\s*[:=]\\s*\\{?['\"`]$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-upgrade/src/codemods/template/is-safe-migration.ts",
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
        index: 6860usize,
        id: "461877df83679092",
        pattern: "\\/\\*\\*\\s*[#@]__KEEP__\\s*\\*\\/\\s*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/rolldown.config.ts",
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
        index: 6522usize,
        id: "b3a0b620fdd15669",
        pattern: "\\([^)]*\\)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/TypeScript/blob/5739027c9a7df24e27123f453a50c011b37717b6/packages/vscode-typescript/src/client.ts",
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
        index: 4542usize,
        id: "e54dcb39b0654920",
        pattern: "@.*:registry$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/config/lib/definitions/index.js",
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
        index: 4773usize,
        id: "f7d112b767472e25",
        pattern: "ClientRouter\\.astro.*\\.ts$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/transitions/vite-plugin-transitions.ts",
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
        index: 6935usize,
        id: "9bafdd3d7cd6fb25",
        pattern: "\\?\\s*\\)\\s*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/tooling/generate-css-data.js",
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
    support::Entry {
        local: 14usize,
        index: 6848usize,
        id: "c48c448260140621",
        pattern: "\\/\\*#\\s*sourceMappingURL=[^*]*\\*\\/\\s*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/tooling/compare-css-minifiers.js",
        dialect: "javascript",
        native: Some(native_count_14),
        rust: Some(rust_count_14),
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
        index: 3731usize,
        id: "c7cb841332b6a1db",
        pattern: ":\\s?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-handlebars/parser-glimmer.js",
        dialect: "javascript",
        native: Some(native_count_15),
        rust: Some(rust_count_15),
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
        index: 4322usize,
        id: "7b41da4eabc2d31b",
        pattern: "<\\/?astro-slot\\b[^>]*>",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/runtime/server/render/component.ts",
        dialect: "javascript",
        native: Some(native_count_16),
        rust: Some(rust_count_16),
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
        index: 4323usize,
        id: "b47c3f2d61347e90",
        pattern: "<\\/?astro-static-slot\\b[^>]*>",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/runtime/server/render/component.ts",
        dialect: "javascript",
        native: Some(native_count_17),
        rust: Some(rust_count_17),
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
        local: 18usize,
        index: 6754usize,
        id: "5dc58a5520bb43e8",
        pattern: "\\.modules?\\.[^.]+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/CssParser.js",
        dialect: "javascript",
        native: Some(native_count_18),
        rust: Some(rust_count_18),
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
    fn setup_native_4f86f0b4037ac0e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4F86F0B4037AC0E7,
        GROUP_NAME,
        "count_javascript_pattern_4f86f0b4037ac0e7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4f86f0b4037ac0e7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4f86f0b4037ac0e7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4f86f0b4037ac0e7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4f86f0b4037ac0e7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4f86f0b4037ac0e7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4f86f0b4037ac0e7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4f86f0b4037ac0e7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4f86f0b4037ac0e7)]
    #[bench::space_run(args = (8usize), setup = setup_native_4f86f0b4037ac0e7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4f86f0b4037ac0e7)]
    #[bench::alternating(args = (10usize), setup = setup_native_4f86f0b4037ac0e7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4f86f0b4037ac0e7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4f86f0b4037ac0e7)]
    fn native_4f86f0b4037ac0e7(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4f86f0b4037ac0e7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4f86f0b4037ac0e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4F86F0B4037AC0E7,
        GROUP_NAME,
        "count_rust_pattern_4f86f0b4037ac0e7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4f86f0b4037ac0e7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4f86f0b4037ac0e7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4f86f0b4037ac0e7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4f86f0b4037ac0e7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4f86f0b4037ac0e7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4f86f0b4037ac0e7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4f86f0b4037ac0e7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4f86f0b4037ac0e7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4f86f0b4037ac0e7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4f86f0b4037ac0e7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4f86f0b4037ac0e7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4f86f0b4037ac0e7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4f86f0b4037ac0e7)]
    fn rust_4f86f0b4037ac0e7(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4f86f0b4037ac0e7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4f86f0b4037ac0e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4F86F0B4037AC0E7,
        GROUP_NAME,
        "count_rust_pattern_4f86f0b4037ac0e7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4f86f0b4037ac0e7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4f86f0b4037ac0e7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4f86f0b4037ac0e7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4f86f0b4037ac0e7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4f86f0b4037ac0e7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4f86f0b4037ac0e7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4f86f0b4037ac0e7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4f86f0b4037ac0e7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4f86f0b4037ac0e7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4f86f0b4037ac0e7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4f86f0b4037ac0e7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4f86f0b4037ac0e7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4f86f0b4037ac0e7)]
    fn reference_4f86f0b4037ac0e7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4f86f0b4037ac0e7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6c4ec26a38cace74(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6C4EC26A38CACE74, GROUP_NAME, "count_rust_n_r_6c4ec26a38cace74")]
    #[bench::empty(args = (0usize), setup = setup_rust_6c4ec26a38cace74)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6c4ec26a38cace74)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6c4ec26a38cace74)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6c4ec26a38cace74)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6c4ec26a38cace74)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6c4ec26a38cace74)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6c4ec26a38cace74)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6c4ec26a38cace74)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6c4ec26a38cace74)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6c4ec26a38cace74)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6c4ec26a38cace74)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6c4ec26a38cace74)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6c4ec26a38cace74)]
    fn rust_6c4ec26a38cace74(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6c4ec26a38cace74"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6c4ec26a38cace74(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6C4EC26A38CACE74,
        GROUP_NAME,
        "count_rust_n_r_6c4ec26a38cace74"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6c4ec26a38cace74)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6c4ec26a38cace74)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6c4ec26a38cace74)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6c4ec26a38cace74)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6c4ec26a38cace74)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6c4ec26a38cace74)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6c4ec26a38cace74)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6c4ec26a38cace74)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6c4ec26a38cace74)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6c4ec26a38cace74)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6c4ec26a38cace74)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6c4ec26a38cace74)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6c4ec26a38cace74)]
    fn reference_6c4ec26a38cace74(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6c4ec26a38cace74"
        );
        std::hint::black_box(result)
    }
    fn setup_native_94f6690fdd768ebc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_94F6690FDD768EBC,
        GROUP_NAME,
        "count_javascript_nsource_94f6690fdd768ebc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_94f6690fdd768ebc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_94f6690fdd768ebc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_94f6690fdd768ebc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_94f6690fdd768ebc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_94f6690fdd768ebc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_94f6690fdd768ebc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_94f6690fdd768ebc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_94f6690fdd768ebc)]
    #[bench::space_run(args = (8usize), setup = setup_native_94f6690fdd768ebc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_94f6690fdd768ebc)]
    #[bench::alternating(args = (10usize), setup = setup_native_94f6690fdd768ebc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_94f6690fdd768ebc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_94f6690fdd768ebc)]
    fn native_94f6690fdd768ebc(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_94f6690fdd768ebc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_94f6690fdd768ebc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_94F6690FDD768EBC,
        GROUP_NAME,
        "count_rust_nsource_94f6690fdd768ebc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_94f6690fdd768ebc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_94f6690fdd768ebc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_94f6690fdd768ebc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_94f6690fdd768ebc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_94f6690fdd768ebc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_94f6690fdd768ebc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_94f6690fdd768ebc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_94f6690fdd768ebc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_94f6690fdd768ebc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_94f6690fdd768ebc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_94f6690fdd768ebc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_94f6690fdd768ebc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_94f6690fdd768ebc)]
    fn rust_94f6690fdd768ebc(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_94f6690fdd768ebc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_94f6690fdd768ebc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_94F6690FDD768EBC,
        GROUP_NAME,
        "count_rust_nsource_94f6690fdd768ebc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_94f6690fdd768ebc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_94f6690fdd768ebc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_94f6690fdd768ebc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_94f6690fdd768ebc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_94f6690fdd768ebc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_94f6690fdd768ebc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_94f6690fdd768ebc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_94f6690fdd768ebc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_94f6690fdd768ebc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_94f6690fdd768ebc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_94f6690fdd768ebc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_94f6690fdd768ebc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_94f6690fdd768ebc)]
    fn reference_94f6690fdd768ebc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_94f6690fdd768ebc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b3e3755c4e257f7a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B3E3755C4E257F7A,
        GROUP_NAME,
        "count_javascript_pattern_b3e3755c4e257f7a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b3e3755c4e257f7a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b3e3755c4e257f7a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b3e3755c4e257f7a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b3e3755c4e257f7a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b3e3755c4e257f7a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b3e3755c4e257f7a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b3e3755c4e257f7a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b3e3755c4e257f7a)]
    #[bench::space_run(args = (8usize), setup = setup_native_b3e3755c4e257f7a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b3e3755c4e257f7a)]
    #[bench::alternating(args = (10usize), setup = setup_native_b3e3755c4e257f7a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b3e3755c4e257f7a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b3e3755c4e257f7a)]
    fn native_b3e3755c4e257f7a(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b3e3755c4e257f7a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b3e3755c4e257f7a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B3E3755C4E257F7A,
        GROUP_NAME,
        "count_rust_pattern_b3e3755c4e257f7a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b3e3755c4e257f7a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b3e3755c4e257f7a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b3e3755c4e257f7a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b3e3755c4e257f7a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b3e3755c4e257f7a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b3e3755c4e257f7a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b3e3755c4e257f7a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b3e3755c4e257f7a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b3e3755c4e257f7a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b3e3755c4e257f7a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b3e3755c4e257f7a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b3e3755c4e257f7a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b3e3755c4e257f7a)]
    fn rust_b3e3755c4e257f7a(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b3e3755c4e257f7a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b3e3755c4e257f7a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B3E3755C4E257F7A,
        GROUP_NAME,
        "count_rust_pattern_b3e3755c4e257f7a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b3e3755c4e257f7a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b3e3755c4e257f7a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b3e3755c4e257f7a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b3e3755c4e257f7a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b3e3755c4e257f7a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b3e3755c4e257f7a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b3e3755c4e257f7a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b3e3755c4e257f7a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b3e3755c4e257f7a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b3e3755c4e257f7a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b3e3755c4e257f7a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b3e3755c4e257f7a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b3e3755c4e257f7a)]
    fn reference_b3e3755c4e257f7a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b3e3755c4e257f7a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ba81e3f4f263ad0d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BA81E3F4F263AD0D,
        GROUP_NAME,
        "count_javascript_s_ba81e3f4f263ad0d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ba81e3f4f263ad0d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ba81e3f4f263ad0d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ba81e3f4f263ad0d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ba81e3f4f263ad0d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ba81e3f4f263ad0d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ba81e3f4f263ad0d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ba81e3f4f263ad0d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ba81e3f4f263ad0d)]
    #[bench::space_run(args = (8usize), setup = setup_native_ba81e3f4f263ad0d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ba81e3f4f263ad0d)]
    #[bench::alternating(args = (10usize), setup = setup_native_ba81e3f4f263ad0d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ba81e3f4f263ad0d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ba81e3f4f263ad0d)]
    fn native_ba81e3f4f263ad0d(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ba81e3f4f263ad0d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ba81e3f4f263ad0d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_BA81E3F4F263AD0D, GROUP_NAME, "count_rust_s_ba81e3f4f263ad0d")]
    #[bench::empty(args = (0usize), setup = setup_rust_ba81e3f4f263ad0d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ba81e3f4f263ad0d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ba81e3f4f263ad0d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ba81e3f4f263ad0d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ba81e3f4f263ad0d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ba81e3f4f263ad0d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ba81e3f4f263ad0d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ba81e3f4f263ad0d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ba81e3f4f263ad0d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ba81e3f4f263ad0d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ba81e3f4f263ad0d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ba81e3f4f263ad0d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ba81e3f4f263ad0d)]
    fn rust_ba81e3f4f263ad0d(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ba81e3f4f263ad0d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ba81e3f4f263ad0d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BA81E3F4F263AD0D,
        GROUP_NAME,
        "count_rust_s_ba81e3f4f263ad0d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ba81e3f4f263ad0d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ba81e3f4f263ad0d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ba81e3f4f263ad0d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ba81e3f4f263ad0d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ba81e3f4f263ad0d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ba81e3f4f263ad0d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ba81e3f4f263ad0d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ba81e3f4f263ad0d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ba81e3f4f263ad0d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ba81e3f4f263ad0d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ba81e3f4f263ad0d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ba81e3f4f263ad0d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ba81e3f4f263ad0d)]
    fn reference_ba81e3f4f263ad0d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ba81e3f4f263ad0d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d4b08d3a07f01258(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D4B08D3A07F01258,
        GROUP_NAME,
        "count_javascript_s_d4b08d3a07f01258"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d4b08d3a07f01258)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d4b08d3a07f01258)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d4b08d3a07f01258)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d4b08d3a07f01258)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d4b08d3a07f01258)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d4b08d3a07f01258)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d4b08d3a07f01258)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d4b08d3a07f01258)]
    #[bench::space_run(args = (8usize), setup = setup_native_d4b08d3a07f01258)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d4b08d3a07f01258)]
    #[bench::alternating(args = (10usize), setup = setup_native_d4b08d3a07f01258)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d4b08d3a07f01258)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d4b08d3a07f01258)]
    fn native_d4b08d3a07f01258(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d4b08d3a07f01258"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d4b08d3a07f01258(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D4B08D3A07F01258, GROUP_NAME, "count_rust_s_d4b08d3a07f01258")]
    #[bench::empty(args = (0usize), setup = setup_rust_d4b08d3a07f01258)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d4b08d3a07f01258)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d4b08d3a07f01258)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d4b08d3a07f01258)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d4b08d3a07f01258)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d4b08d3a07f01258)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d4b08d3a07f01258)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d4b08d3a07f01258)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d4b08d3a07f01258)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d4b08d3a07f01258)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d4b08d3a07f01258)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d4b08d3a07f01258)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d4b08d3a07f01258)]
    fn rust_d4b08d3a07f01258(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d4b08d3a07f01258"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d4b08d3a07f01258(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D4B08D3A07F01258,
        GROUP_NAME,
        "count_rust_s_d4b08d3a07f01258"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d4b08d3a07f01258)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d4b08d3a07f01258)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d4b08d3a07f01258)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d4b08d3a07f01258)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d4b08d3a07f01258)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d4b08d3a07f01258)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d4b08d3a07f01258)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d4b08d3a07f01258)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d4b08d3a07f01258)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d4b08d3a07f01258)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d4b08d3a07f01258)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d4b08d3a07f01258)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d4b08d3a07f01258)]
    fn reference_d4b08d3a07f01258(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d4b08d3a07f01258"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e83c269583faa8bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E83C269583FAA8BD,
        GROUP_NAME,
        "count_javascript_pattern_e83c269583faa8bd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e83c269583faa8bd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e83c269583faa8bd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e83c269583faa8bd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e83c269583faa8bd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e83c269583faa8bd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e83c269583faa8bd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e83c269583faa8bd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e83c269583faa8bd)]
    #[bench::space_run(args = (8usize), setup = setup_native_e83c269583faa8bd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e83c269583faa8bd)]
    #[bench::alternating(args = (10usize), setup = setup_native_e83c269583faa8bd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e83c269583faa8bd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e83c269583faa8bd)]
    fn native_e83c269583faa8bd(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e83c269583faa8bd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e83c269583faa8bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E83C269583FAA8BD,
        GROUP_NAME,
        "count_rust_pattern_e83c269583faa8bd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e83c269583faa8bd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e83c269583faa8bd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e83c269583faa8bd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e83c269583faa8bd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e83c269583faa8bd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e83c269583faa8bd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e83c269583faa8bd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e83c269583faa8bd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e83c269583faa8bd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e83c269583faa8bd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e83c269583faa8bd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e83c269583faa8bd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e83c269583faa8bd)]
    fn rust_e83c269583faa8bd(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e83c269583faa8bd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e83c269583faa8bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E83C269583FAA8BD,
        GROUP_NAME,
        "count_rust_pattern_e83c269583faa8bd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e83c269583faa8bd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e83c269583faa8bd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e83c269583faa8bd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e83c269583faa8bd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e83c269583faa8bd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e83c269583faa8bd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e83c269583faa8bd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e83c269583faa8bd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e83c269583faa8bd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e83c269583faa8bd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e83c269583faa8bd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e83c269583faa8bd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e83c269583faa8bd)]
    fn reference_e83c269583faa8bd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e83c269583faa8bd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ea0040a35d6dd5cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EA0040A35D6DD5CD,
        GROUP_NAME,
        "count_javascript_pattern_ea0040a35d6dd5cd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ea0040a35d6dd5cd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ea0040a35d6dd5cd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ea0040a35d6dd5cd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ea0040a35d6dd5cd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ea0040a35d6dd5cd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ea0040a35d6dd5cd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ea0040a35d6dd5cd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ea0040a35d6dd5cd)]
    #[bench::space_run(args = (8usize), setup = setup_native_ea0040a35d6dd5cd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ea0040a35d6dd5cd)]
    #[bench::alternating(args = (10usize), setup = setup_native_ea0040a35d6dd5cd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ea0040a35d6dd5cd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ea0040a35d6dd5cd)]
    fn native_ea0040a35d6dd5cd(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ea0040a35d6dd5cd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ea0040a35d6dd5cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EA0040A35D6DD5CD,
        GROUP_NAME,
        "count_rust_pattern_ea0040a35d6dd5cd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ea0040a35d6dd5cd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ea0040a35d6dd5cd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ea0040a35d6dd5cd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ea0040a35d6dd5cd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ea0040a35d6dd5cd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ea0040a35d6dd5cd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ea0040a35d6dd5cd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ea0040a35d6dd5cd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ea0040a35d6dd5cd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ea0040a35d6dd5cd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ea0040a35d6dd5cd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ea0040a35d6dd5cd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ea0040a35d6dd5cd)]
    fn rust_ea0040a35d6dd5cd(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ea0040a35d6dd5cd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ea0040a35d6dd5cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EA0040A35D6DD5CD,
        GROUP_NAME,
        "count_rust_pattern_ea0040a35d6dd5cd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ea0040a35d6dd5cd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ea0040a35d6dd5cd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ea0040a35d6dd5cd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ea0040a35d6dd5cd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ea0040a35d6dd5cd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ea0040a35d6dd5cd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ea0040a35d6dd5cd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ea0040a35d6dd5cd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ea0040a35d6dd5cd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ea0040a35d6dd5cd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ea0040a35d6dd5cd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ea0040a35d6dd5cd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ea0040a35d6dd5cd)]
    fn reference_ea0040a35d6dd5cd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ea0040a35d6dd5cd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_873bc0b72114c4f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_873BC0B72114C4F4,
        GROUP_NAME,
        "count_javascript_variant_s_s_873bc0b72114c4f4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_873bc0b72114c4f4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_873bc0b72114c4f4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_873bc0b72114c4f4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_873bc0b72114c4f4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_873bc0b72114c4f4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_873bc0b72114c4f4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_873bc0b72114c4f4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_873bc0b72114c4f4)]
    #[bench::space_run(args = (8usize), setup = setup_native_873bc0b72114c4f4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_873bc0b72114c4f4)]
    #[bench::alternating(args = (10usize), setup = setup_native_873bc0b72114c4f4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_873bc0b72114c4f4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_873bc0b72114c4f4)]
    fn native_873bc0b72114c4f4(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_873bc0b72114c4f4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_873bc0b72114c4f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_873BC0B72114C4F4,
        GROUP_NAME,
        "count_rust_variant_s_s_873bc0b72114c4f4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_873bc0b72114c4f4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_873bc0b72114c4f4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_873bc0b72114c4f4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_873bc0b72114c4f4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_873bc0b72114c4f4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_873bc0b72114c4f4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_873bc0b72114c4f4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_873bc0b72114c4f4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_873bc0b72114c4f4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_873bc0b72114c4f4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_873bc0b72114c4f4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_873bc0b72114c4f4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_873bc0b72114c4f4)]
    fn rust_873bc0b72114c4f4(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_873bc0b72114c4f4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_873bc0b72114c4f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_873BC0B72114C4F4,
        GROUP_NAME,
        "count_rust_variant_s_s_873bc0b72114c4f4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_873bc0b72114c4f4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_873bc0b72114c4f4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_873bc0b72114c4f4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_873bc0b72114c4f4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_873bc0b72114c4f4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_873bc0b72114c4f4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_873bc0b72114c4f4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_873bc0b72114c4f4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_873bc0b72114c4f4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_873bc0b72114c4f4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_873bc0b72114c4f4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_873bc0b72114c4f4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_873bc0b72114c4f4)]
    fn reference_873bc0b72114c4f4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_873bc0b72114c4f4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_461877df83679092(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_461877DF83679092,
        GROUP_NAME,
        "count_javascript_s_keep_s_s_461877df83679092"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_461877df83679092)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_461877df83679092)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_461877df83679092)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_461877df83679092)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_461877df83679092)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_461877df83679092)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_461877df83679092)]
    #[bench::zero_run(args = (7usize), setup = setup_native_461877df83679092)]
    #[bench::space_run(args = (8usize), setup = setup_native_461877df83679092)]
    #[bench::newline_run(args = (9usize), setup = setup_native_461877df83679092)]
    #[bench::alternating(args = (10usize), setup = setup_native_461877df83679092)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_461877df83679092)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_461877df83679092)]
    fn native_461877df83679092(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_461877df83679092"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_461877df83679092(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_461877DF83679092,
        GROUP_NAME,
        "count_rust_s_keep_s_s_461877df83679092"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_461877df83679092)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_461877df83679092)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_461877df83679092)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_461877df83679092)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_461877df83679092)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_461877df83679092)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_461877df83679092)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_461877df83679092)]
    #[bench::space_run(args = (8usize), setup = setup_rust_461877df83679092)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_461877df83679092)]
    #[bench::alternating(args = (10usize), setup = setup_rust_461877df83679092)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_461877df83679092)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_461877df83679092)]
    fn rust_461877df83679092(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_461877df83679092"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_461877df83679092(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_461877DF83679092,
        GROUP_NAME,
        "count_rust_s_keep_s_s_461877df83679092"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_461877df83679092)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_461877df83679092)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_461877df83679092)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_461877df83679092)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_461877df83679092)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_461877df83679092)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_461877df83679092)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_461877df83679092)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_461877df83679092)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_461877df83679092)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_461877df83679092)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_461877df83679092)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_461877df83679092)]
    fn reference_461877df83679092(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_461877df83679092"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b3a0b620fdd15669(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B3A0B620FDD15669,
        GROUP_NAME,
        "count_rust_pattern_b3a0b620fdd15669"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b3a0b620fdd15669)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b3a0b620fdd15669)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b3a0b620fdd15669)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b3a0b620fdd15669)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b3a0b620fdd15669)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b3a0b620fdd15669)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b3a0b620fdd15669)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b3a0b620fdd15669)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b3a0b620fdd15669)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b3a0b620fdd15669)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b3a0b620fdd15669)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b3a0b620fdd15669)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b3a0b620fdd15669)]
    fn rust_b3a0b620fdd15669(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b3a0b620fdd15669"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b3a0b620fdd15669(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B3A0B620FDD15669,
        GROUP_NAME,
        "count_rust_pattern_b3a0b620fdd15669"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b3a0b620fdd15669)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b3a0b620fdd15669)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b3a0b620fdd15669)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b3a0b620fdd15669)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b3a0b620fdd15669)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b3a0b620fdd15669)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b3a0b620fdd15669)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b3a0b620fdd15669)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b3a0b620fdd15669)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b3a0b620fdd15669)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b3a0b620fdd15669)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b3a0b620fdd15669)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b3a0b620fdd15669)]
    fn reference_b3a0b620fdd15669(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b3a0b620fdd15669"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e54dcb39b0654920(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E54DCB39B0654920,
        GROUP_NAME,
        "count_javascript_registry_e54dcb39b0654920"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e54dcb39b0654920)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e54dcb39b0654920)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e54dcb39b0654920)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e54dcb39b0654920)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e54dcb39b0654920)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e54dcb39b0654920)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e54dcb39b0654920)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e54dcb39b0654920)]
    #[bench::space_run(args = (8usize), setup = setup_native_e54dcb39b0654920)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e54dcb39b0654920)]
    #[bench::alternating(args = (10usize), setup = setup_native_e54dcb39b0654920)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e54dcb39b0654920)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e54dcb39b0654920)]
    fn native_e54dcb39b0654920(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e54dcb39b0654920"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e54dcb39b0654920(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E54DCB39B0654920,
        GROUP_NAME,
        "count_rust_registry_e54dcb39b0654920"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e54dcb39b0654920)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e54dcb39b0654920)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e54dcb39b0654920)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e54dcb39b0654920)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e54dcb39b0654920)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e54dcb39b0654920)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e54dcb39b0654920)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e54dcb39b0654920)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e54dcb39b0654920)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e54dcb39b0654920)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e54dcb39b0654920)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e54dcb39b0654920)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e54dcb39b0654920)]
    fn rust_e54dcb39b0654920(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e54dcb39b0654920"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e54dcb39b0654920(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E54DCB39B0654920,
        GROUP_NAME,
        "count_rust_registry_e54dcb39b0654920"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e54dcb39b0654920)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e54dcb39b0654920)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e54dcb39b0654920)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e54dcb39b0654920)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e54dcb39b0654920)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e54dcb39b0654920)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e54dcb39b0654920)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e54dcb39b0654920)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e54dcb39b0654920)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e54dcb39b0654920)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e54dcb39b0654920)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e54dcb39b0654920)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e54dcb39b0654920)]
    fn reference_e54dcb39b0654920(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e54dcb39b0654920"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f7d112b767472e25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F7D112B767472E25,
        GROUP_NAME,
        "count_javascript_clientrouter_astro_ts_f7d112b767472e25"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f7d112b767472e25)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f7d112b767472e25)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f7d112b767472e25)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f7d112b767472e25)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f7d112b767472e25)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f7d112b767472e25)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f7d112b767472e25)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f7d112b767472e25)]
    #[bench::space_run(args = (8usize), setup = setup_native_f7d112b767472e25)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f7d112b767472e25)]
    #[bench::alternating(args = (10usize), setup = setup_native_f7d112b767472e25)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f7d112b767472e25)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f7d112b767472e25)]
    fn native_f7d112b767472e25(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f7d112b767472e25"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f7d112b767472e25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F7D112B767472E25,
        GROUP_NAME,
        "count_rust_clientrouter_astro_ts_f7d112b767472e25"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f7d112b767472e25)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f7d112b767472e25)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f7d112b767472e25)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f7d112b767472e25)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f7d112b767472e25)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f7d112b767472e25)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f7d112b767472e25)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f7d112b767472e25)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f7d112b767472e25)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f7d112b767472e25)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f7d112b767472e25)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f7d112b767472e25)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f7d112b767472e25)]
    fn rust_f7d112b767472e25(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f7d112b767472e25"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f7d112b767472e25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F7D112B767472E25,
        GROUP_NAME,
        "count_rust_clientrouter_astro_ts_f7d112b767472e25"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f7d112b767472e25)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f7d112b767472e25)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f7d112b767472e25)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f7d112b767472e25)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f7d112b767472e25)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f7d112b767472e25)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f7d112b767472e25)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f7d112b767472e25)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f7d112b767472e25)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f7d112b767472e25)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f7d112b767472e25)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f7d112b767472e25)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f7d112b767472e25)]
    fn reference_f7d112b767472e25(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f7d112b767472e25"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9bafdd3d7cd6fb25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9BAFDD3D7CD6FB25,
        GROUP_NAME,
        "count_javascript_s_s_9bafdd3d7cd6fb25"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9bafdd3d7cd6fb25)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9bafdd3d7cd6fb25)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9bafdd3d7cd6fb25)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9bafdd3d7cd6fb25)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9bafdd3d7cd6fb25)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9bafdd3d7cd6fb25)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9bafdd3d7cd6fb25)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9bafdd3d7cd6fb25)]
    #[bench::space_run(args = (8usize), setup = setup_native_9bafdd3d7cd6fb25)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9bafdd3d7cd6fb25)]
    #[bench::alternating(args = (10usize), setup = setup_native_9bafdd3d7cd6fb25)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9bafdd3d7cd6fb25)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9bafdd3d7cd6fb25)]
    fn native_9bafdd3d7cd6fb25(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9bafdd3d7cd6fb25"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9bafdd3d7cd6fb25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_9BAFDD3D7CD6FB25, GROUP_NAME, "count_rust_s_s_9bafdd3d7cd6fb25")]
    #[bench::empty(args = (0usize), setup = setup_rust_9bafdd3d7cd6fb25)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9bafdd3d7cd6fb25)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9bafdd3d7cd6fb25)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9bafdd3d7cd6fb25)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9bafdd3d7cd6fb25)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9bafdd3d7cd6fb25)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9bafdd3d7cd6fb25)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9bafdd3d7cd6fb25)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9bafdd3d7cd6fb25)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9bafdd3d7cd6fb25)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9bafdd3d7cd6fb25)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9bafdd3d7cd6fb25)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9bafdd3d7cd6fb25)]
    fn rust_9bafdd3d7cd6fb25(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9bafdd3d7cd6fb25"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9bafdd3d7cd6fb25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9BAFDD3D7CD6FB25,
        GROUP_NAME,
        "count_rust_s_s_9bafdd3d7cd6fb25"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9bafdd3d7cd6fb25)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9bafdd3d7cd6fb25)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9bafdd3d7cd6fb25)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9bafdd3d7cd6fb25)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9bafdd3d7cd6fb25)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9bafdd3d7cd6fb25)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9bafdd3d7cd6fb25)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9bafdd3d7cd6fb25)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9bafdd3d7cd6fb25)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9bafdd3d7cd6fb25)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9bafdd3d7cd6fb25)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9bafdd3d7cd6fb25)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9bafdd3d7cd6fb25)]
    fn reference_9bafdd3d7cd6fb25(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9bafdd3d7cd6fb25"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c48c448260140621(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C48C448260140621,
        GROUP_NAME,
        "count_javascript_s_sourcemappingurl_s_c48c448260140621"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c48c448260140621)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c48c448260140621)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c48c448260140621)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c48c448260140621)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c48c448260140621)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c48c448260140621)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c48c448260140621)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c48c448260140621)]
    #[bench::space_run(args = (8usize), setup = setup_native_c48c448260140621)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c48c448260140621)]
    #[bench::alternating(args = (10usize), setup = setup_native_c48c448260140621)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c48c448260140621)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c48c448260140621)]
    fn native_c48c448260140621(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c48c448260140621"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c48c448260140621(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C48C448260140621,
        GROUP_NAME,
        "count_rust_s_sourcemappingurl_s_c48c448260140621"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c48c448260140621)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c48c448260140621)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c48c448260140621)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c48c448260140621)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c48c448260140621)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c48c448260140621)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c48c448260140621)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c48c448260140621)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c48c448260140621)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c48c448260140621)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c48c448260140621)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c48c448260140621)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c48c448260140621)]
    fn rust_c48c448260140621(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c48c448260140621"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c48c448260140621(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C48C448260140621,
        GROUP_NAME,
        "count_rust_s_sourcemappingurl_s_c48c448260140621"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c48c448260140621)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c48c448260140621)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c48c448260140621)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c48c448260140621)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c48c448260140621)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c48c448260140621)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c48c448260140621)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c48c448260140621)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c48c448260140621)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c48c448260140621)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c48c448260140621)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c48c448260140621)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c48c448260140621)]
    fn reference_c48c448260140621(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c48c448260140621"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c7cb841332b6a1db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C7CB841332B6A1DB,
        GROUP_NAME,
        "count_javascript_s_c7cb841332b6a1db"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c7cb841332b6a1db)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c7cb841332b6a1db)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c7cb841332b6a1db)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c7cb841332b6a1db)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c7cb841332b6a1db)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c7cb841332b6a1db)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c7cb841332b6a1db)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c7cb841332b6a1db)]
    #[bench::space_run(args = (8usize), setup = setup_native_c7cb841332b6a1db)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c7cb841332b6a1db)]
    #[bench::alternating(args = (10usize), setup = setup_native_c7cb841332b6a1db)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c7cb841332b6a1db)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c7cb841332b6a1db)]
    fn native_c7cb841332b6a1db(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c7cb841332b6a1db"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c7cb841332b6a1db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C7CB841332B6A1DB, GROUP_NAME, "count_rust_s_c7cb841332b6a1db")]
    #[bench::empty(args = (0usize), setup = setup_rust_c7cb841332b6a1db)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c7cb841332b6a1db)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c7cb841332b6a1db)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c7cb841332b6a1db)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c7cb841332b6a1db)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c7cb841332b6a1db)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c7cb841332b6a1db)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c7cb841332b6a1db)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c7cb841332b6a1db)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c7cb841332b6a1db)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c7cb841332b6a1db)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c7cb841332b6a1db)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c7cb841332b6a1db)]
    fn rust_c7cb841332b6a1db(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c7cb841332b6a1db"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c7cb841332b6a1db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C7CB841332B6A1DB,
        GROUP_NAME,
        "count_rust_s_c7cb841332b6a1db"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c7cb841332b6a1db)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c7cb841332b6a1db)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c7cb841332b6a1db)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c7cb841332b6a1db)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c7cb841332b6a1db)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c7cb841332b6a1db)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c7cb841332b6a1db)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c7cb841332b6a1db)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c7cb841332b6a1db)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c7cb841332b6a1db)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c7cb841332b6a1db)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c7cb841332b6a1db)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c7cb841332b6a1db)]
    fn reference_c7cb841332b6a1db(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c7cb841332b6a1db"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7b41da4eabc2d31b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7B41DA4EABC2D31B,
        GROUP_NAME,
        "count_javascript_astro_slot_b_7b41da4eabc2d31b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7b41da4eabc2d31b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7b41da4eabc2d31b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7b41da4eabc2d31b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7b41da4eabc2d31b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7b41da4eabc2d31b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7b41da4eabc2d31b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7b41da4eabc2d31b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7b41da4eabc2d31b)]
    #[bench::space_run(args = (8usize), setup = setup_native_7b41da4eabc2d31b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7b41da4eabc2d31b)]
    #[bench::alternating(args = (10usize), setup = setup_native_7b41da4eabc2d31b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7b41da4eabc2d31b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7b41da4eabc2d31b)]
    fn native_7b41da4eabc2d31b(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7b41da4eabc2d31b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7b41da4eabc2d31b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7B41DA4EABC2D31B,
        GROUP_NAME,
        "count_rust_astro_slot_b_7b41da4eabc2d31b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7b41da4eabc2d31b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7b41da4eabc2d31b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7b41da4eabc2d31b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7b41da4eabc2d31b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7b41da4eabc2d31b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7b41da4eabc2d31b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7b41da4eabc2d31b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7b41da4eabc2d31b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7b41da4eabc2d31b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7b41da4eabc2d31b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7b41da4eabc2d31b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7b41da4eabc2d31b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7b41da4eabc2d31b)]
    fn rust_7b41da4eabc2d31b(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7b41da4eabc2d31b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7b41da4eabc2d31b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7B41DA4EABC2D31B,
        GROUP_NAME,
        "count_rust_astro_slot_b_7b41da4eabc2d31b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7b41da4eabc2d31b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7b41da4eabc2d31b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7b41da4eabc2d31b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7b41da4eabc2d31b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7b41da4eabc2d31b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7b41da4eabc2d31b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7b41da4eabc2d31b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7b41da4eabc2d31b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7b41da4eabc2d31b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7b41da4eabc2d31b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7b41da4eabc2d31b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7b41da4eabc2d31b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7b41da4eabc2d31b)]
    fn reference_7b41da4eabc2d31b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7b41da4eabc2d31b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b47c3f2d61347e90(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B47C3F2D61347E90,
        GROUP_NAME,
        "count_javascript_astro_static_slot_b_b47c3f2d61347e90"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b47c3f2d61347e90)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b47c3f2d61347e90)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b47c3f2d61347e90)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b47c3f2d61347e90)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b47c3f2d61347e90)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b47c3f2d61347e90)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b47c3f2d61347e90)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b47c3f2d61347e90)]
    #[bench::space_run(args = (8usize), setup = setup_native_b47c3f2d61347e90)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b47c3f2d61347e90)]
    #[bench::alternating(args = (10usize), setup = setup_native_b47c3f2d61347e90)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b47c3f2d61347e90)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b47c3f2d61347e90)]
    fn native_b47c3f2d61347e90(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b47c3f2d61347e90"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b47c3f2d61347e90(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B47C3F2D61347E90,
        GROUP_NAME,
        "count_rust_astro_static_slot_b_b47c3f2d61347e90"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b47c3f2d61347e90)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b47c3f2d61347e90)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b47c3f2d61347e90)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b47c3f2d61347e90)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b47c3f2d61347e90)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b47c3f2d61347e90)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b47c3f2d61347e90)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b47c3f2d61347e90)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b47c3f2d61347e90)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b47c3f2d61347e90)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b47c3f2d61347e90)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b47c3f2d61347e90)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b47c3f2d61347e90)]
    fn rust_b47c3f2d61347e90(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b47c3f2d61347e90"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b47c3f2d61347e90(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B47C3F2D61347E90,
        GROUP_NAME,
        "count_rust_astro_static_slot_b_b47c3f2d61347e90"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b47c3f2d61347e90)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b47c3f2d61347e90)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b47c3f2d61347e90)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b47c3f2d61347e90)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b47c3f2d61347e90)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b47c3f2d61347e90)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b47c3f2d61347e90)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b47c3f2d61347e90)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b47c3f2d61347e90)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b47c3f2d61347e90)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b47c3f2d61347e90)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b47c3f2d61347e90)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b47c3f2d61347e90)]
    fn reference_b47c3f2d61347e90(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b47c3f2d61347e90"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5dc58a5520bb43e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5DC58A5520BB43E8,
        GROUP_NAME,
        "count_rust_modules_5dc58a5520bb43e8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5dc58a5520bb43e8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5dc58a5520bb43e8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5dc58a5520bb43e8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5dc58a5520bb43e8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5dc58a5520bb43e8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5dc58a5520bb43e8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5dc58a5520bb43e8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5dc58a5520bb43e8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5dc58a5520bb43e8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5dc58a5520bb43e8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5dc58a5520bb43e8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5dc58a5520bb43e8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5dc58a5520bb43e8)]
    fn rust_5dc58a5520bb43e8(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5dc58a5520bb43e8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5dc58a5520bb43e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5DC58A5520BB43E8,
        GROUP_NAME,
        "count_rust_modules_5dc58a5520bb43e8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5dc58a5520bb43e8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5dc58a5520bb43e8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5dc58a5520bb43e8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5dc58a5520bb43e8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5dc58a5520bb43e8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5dc58a5520bb43e8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5dc58a5520bb43e8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5dc58a5520bb43e8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5dc58a5520bb43e8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5dc58a5520bb43e8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5dc58a5520bb43e8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5dc58a5520bb43e8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5dc58a5520bb43e8)]
    fn reference_5dc58a5520bb43e8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5dc58a5520bb43e8"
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
                criterion::BenchmarkId::new(NATIVE_4F86F0B4037AC0E7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4f86f0b4037ac0e7(regime);
                    bencher.iter(|| native_4f86f0b4037ac0e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4F86F0B4037AC0E7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4f86f0b4037ac0e7(regime);
                    bencher.iter(|| rust_4f86f0b4037ac0e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4F86F0B4037AC0E7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4f86f0b4037ac0e7(regime);
                    bencher.iter(|| reference_4f86f0b4037ac0e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6C4EC26A38CACE74.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6c4ec26a38cace74(regime);
                    bencher.iter(|| rust_6c4ec26a38cace74(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6C4EC26A38CACE74.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6c4ec26a38cace74(regime);
                    bencher.iter(|| reference_6c4ec26a38cace74(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_94F6690FDD768EBC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_94f6690fdd768ebc(regime);
                    bencher.iter(|| native_94f6690fdd768ebc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_94F6690FDD768EBC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_94f6690fdd768ebc(regime);
                    bencher.iter(|| rust_94f6690fdd768ebc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_94F6690FDD768EBC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_94f6690fdd768ebc(regime);
                    bencher.iter(|| reference_94f6690fdd768ebc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B3E3755C4E257F7A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b3e3755c4e257f7a(regime);
                    bencher.iter(|| native_b3e3755c4e257f7a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B3E3755C4E257F7A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b3e3755c4e257f7a(regime);
                    bencher.iter(|| rust_b3e3755c4e257f7a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B3E3755C4E257F7A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b3e3755c4e257f7a(regime);
                    bencher.iter(|| reference_b3e3755c4e257f7a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BA81E3F4F263AD0D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ba81e3f4f263ad0d(regime);
                    bencher.iter(|| native_ba81e3f4f263ad0d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BA81E3F4F263AD0D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ba81e3f4f263ad0d(regime);
                    bencher.iter(|| rust_ba81e3f4f263ad0d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BA81E3F4F263AD0D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ba81e3f4f263ad0d(regime);
                    bencher.iter(|| reference_ba81e3f4f263ad0d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D4B08D3A07F01258.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d4b08d3a07f01258(regime);
                    bencher.iter(|| native_d4b08d3a07f01258(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D4B08D3A07F01258.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d4b08d3a07f01258(regime);
                    bencher.iter(|| rust_d4b08d3a07f01258(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D4B08D3A07F01258.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d4b08d3a07f01258(regime);
                    bencher.iter(|| reference_d4b08d3a07f01258(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E83C269583FAA8BD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e83c269583faa8bd(regime);
                    bencher.iter(|| native_e83c269583faa8bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E83C269583FAA8BD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e83c269583faa8bd(regime);
                    bencher.iter(|| rust_e83c269583faa8bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E83C269583FAA8BD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e83c269583faa8bd(regime);
                    bencher.iter(|| reference_e83c269583faa8bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EA0040A35D6DD5CD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ea0040a35d6dd5cd(regime);
                    bencher.iter(|| native_ea0040a35d6dd5cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EA0040A35D6DD5CD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ea0040a35d6dd5cd(regime);
                    bencher.iter(|| rust_ea0040a35d6dd5cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EA0040A35D6DD5CD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ea0040a35d6dd5cd(regime);
                    bencher.iter(|| reference_ea0040a35d6dd5cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_873BC0B72114C4F4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_873bc0b72114c4f4(regime);
                    bencher.iter(|| native_873bc0b72114c4f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_873BC0B72114C4F4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_873bc0b72114c4f4(regime);
                    bencher.iter(|| rust_873bc0b72114c4f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_873BC0B72114C4F4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_873bc0b72114c4f4(regime);
                    bencher.iter(|| reference_873bc0b72114c4f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_461877DF83679092.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_461877df83679092(regime);
                    bencher.iter(|| native_461877df83679092(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_461877DF83679092.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_461877df83679092(regime);
                    bencher.iter(|| rust_461877df83679092(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_461877DF83679092.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_461877df83679092(regime);
                    bencher.iter(|| reference_461877df83679092(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B3A0B620FDD15669.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b3a0b620fdd15669(regime);
                    bencher.iter(|| rust_b3a0b620fdd15669(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B3A0B620FDD15669.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b3a0b620fdd15669(regime);
                    bencher.iter(|| reference_b3a0b620fdd15669(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E54DCB39B0654920.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e54dcb39b0654920(regime);
                    bencher.iter(|| native_e54dcb39b0654920(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E54DCB39B0654920.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e54dcb39b0654920(regime);
                    bencher.iter(|| rust_e54dcb39b0654920(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E54DCB39B0654920.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e54dcb39b0654920(regime);
                    bencher.iter(|| reference_e54dcb39b0654920(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F7D112B767472E25.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f7d112b767472e25(regime);
                    bencher.iter(|| native_f7d112b767472e25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F7D112B767472E25.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f7d112b767472e25(regime);
                    bencher.iter(|| rust_f7d112b767472e25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F7D112B767472E25.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f7d112b767472e25(regime);
                    bencher.iter(|| reference_f7d112b767472e25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9BAFDD3D7CD6FB25.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9bafdd3d7cd6fb25(regime);
                    bencher.iter(|| native_9bafdd3d7cd6fb25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9BAFDD3D7CD6FB25.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9bafdd3d7cd6fb25(regime);
                    bencher.iter(|| rust_9bafdd3d7cd6fb25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9BAFDD3D7CD6FB25.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9bafdd3d7cd6fb25(regime);
                    bencher.iter(|| reference_9bafdd3d7cd6fb25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C48C448260140621.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c48c448260140621(regime);
                    bencher.iter(|| native_c48c448260140621(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C48C448260140621.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c48c448260140621(regime);
                    bencher.iter(|| rust_c48c448260140621(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C48C448260140621.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c48c448260140621(regime);
                    bencher.iter(|| reference_c48c448260140621(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C7CB841332B6A1DB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c7cb841332b6a1db(regime);
                    bencher.iter(|| native_c7cb841332b6a1db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C7CB841332B6A1DB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c7cb841332b6a1db(regime);
                    bencher.iter(|| rust_c7cb841332b6a1db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C7CB841332B6A1DB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c7cb841332b6a1db(regime);
                    bencher.iter(|| reference_c7cb841332b6a1db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7B41DA4EABC2D31B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7b41da4eabc2d31b(regime);
                    bencher.iter(|| native_7b41da4eabc2d31b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7B41DA4EABC2D31B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7b41da4eabc2d31b(regime);
                    bencher.iter(|| rust_7b41da4eabc2d31b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7B41DA4EABC2D31B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7b41da4eabc2d31b(regime);
                    bencher.iter(|| reference_7b41da4eabc2d31b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B47C3F2D61347E90.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b47c3f2d61347e90(regime);
                    bencher.iter(|| native_b47c3f2d61347e90(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B47C3F2D61347E90.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b47c3f2d61347e90(regime);
                    bencher.iter(|| rust_b47c3f2d61347e90(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B47C3F2D61347E90.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b47c3f2d61347e90(regime);
                    bencher.iter(|| reference_b47c3f2d61347e90(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5DC58A5520BB43E8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5dc58a5520bb43e8(regime);
                    bencher.iter(|| rust_5dc58a5520bb43e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5DC58A5520BB43E8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5dc58a5520bb43e8(regime);
                    bencher.iter(|| reference_5dc58a5520bb43e8(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_4F86F0B4037AC0E7 , RUST_4F86F0B4037AC0E7 , REFERENCE_4F86F0B4037AC0E7 , RUST_6C4EC26A38CACE74 , REFERENCE_6C4EC26A38CACE74 , NATIVE_94F6690FDD768EBC , RUST_94F6690FDD768EBC , REFERENCE_94F6690FDD768EBC , NATIVE_B3E3755C4E257F7A , RUST_B3E3755C4E257F7A , REFERENCE_B3E3755C4E257F7A , NATIVE_BA81E3F4F263AD0D , RUST_BA81E3F4F263AD0D , REFERENCE_BA81E3F4F263AD0D , NATIVE_D4B08D3A07F01258 , RUST_D4B08D3A07F01258 , REFERENCE_D4B08D3A07F01258 , NATIVE_E83C269583FAA8BD , RUST_E83C269583FAA8BD , REFERENCE_E83C269583FAA8BD , NATIVE_EA0040A35D6DD5CD , RUST_EA0040A35D6DD5CD , REFERENCE_EA0040A35D6DD5CD , NATIVE_873BC0B72114C4F4 , RUST_873BC0B72114C4F4 , REFERENCE_873BC0B72114C4F4 , NATIVE_461877DF83679092 , RUST_461877DF83679092 , REFERENCE_461877DF83679092 , RUST_B3A0B620FDD15669 , REFERENCE_B3A0B620FDD15669 , NATIVE_E54DCB39B0654920 , RUST_E54DCB39B0654920 , REFERENCE_E54DCB39B0654920 , NATIVE_F7D112B767472E25 , RUST_F7D112B767472E25 , REFERENCE_F7D112B767472E25 , NATIVE_9BAFDD3D7CD6FB25 , RUST_9BAFDD3D7CD6FB25 , REFERENCE_9BAFDD3D7CD6FB25 , NATIVE_C48C448260140621 , RUST_C48C448260140621 , REFERENCE_C48C448260140621 , NATIVE_C7CB841332B6A1DB , RUST_C7CB841332B6A1DB , REFERENCE_C7CB841332B6A1DB , NATIVE_7B41DA4EABC2D31B , RUST_7B41DA4EABC2D31B , REFERENCE_7B41DA4EABC2D31B , NATIVE_B47C3F2D61347E90 , RUST_B47C3F2D61347E90 , REFERENCE_B47C3F2D61347E90 , RUST_5DC58A5520BB43E8 , REFERENCE_5DC58A5520BB43E8] , } , } ,);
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
