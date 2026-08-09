//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_class_ascii_anchored_001";
regexity::regex!(Native0, "^[yt]$", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^[yt]$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^[:;{]$", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^[:;{]$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^[A-Za-z0-9]$", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^[A-Za-z0-9]$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^[*xX]$", dialect = JavaScript);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^[*xX]$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^[)\\]}>*]$", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^[)\\]}>*]$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^[)\\]}>]$", dialect = JavaScript);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^[)\\]}>]$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^[-+*/]$", dialect = JavaScript);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^[-+*/]$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^[a-z]:", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^[a-z]:", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^[ab]\\/", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^[ab]\\/", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^[a-zA-Z]:", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^[a-zA-Z]:", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^[A-Za-z]:\\\\", dialect = JavaScript);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^[A-Za-z]:\\\\", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^[A-Z]:", dialect = JavaScript);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^[A-Z]:", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^[A-Za-z]:", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^[A-Za-z]:", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^[a-z]:$", dialect = JavaScript);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^[a-z]:$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^[a-z]:[\\\\/]", dialect = JavaScript);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^[a-z]:[\\\\/]", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "^[\"']tailwindcss\\/components[\"']",
    dialect = JavaScript
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "^[\"']tailwindcss\\/components[\"']",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "^[\"']tailwindcss\\/base[\"']",
    dialect = JavaScript
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^[\"']tailwindcss\\/base[\"']", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^[a-zA-Z]:[/\\\\]", dialect = JavaScript);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^[a-zA-Z]:[/\\\\]", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^[A-Za-z]:[\\\\/]", dialect = JavaScript);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^[A-Za-z]:[\\\\/]", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "^[\"']tailwindcss\\/utilities[\"']",
    dialect = JavaScript
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^[\"']tailwindcss\\/utilities[\"']", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^[a-z]:[/\\\\]", dialect = JavaScript);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^[a-z]:[/\\\\]", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^[\"']tailwindcss[\"']", dialect = JavaScript);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^[\"']tailwindcss[\"']", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "^[\"']tailwindcss\\/components[\"']$",
    dialect = JavaScript
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "^[\"']tailwindcss\\/components[\"']$",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "^[\"']tailwindcss\\/tailwind\\.css[\"']$",
    dialect = JavaScript
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "^[\"']tailwindcss\\/tailwind\\.css[\"']$",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "^[\"']tailwindcss\\/utilities[\"']$",
    dialect = JavaScript
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "^[\"']tailwindcss\\/utilities[\"']$",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "^[\"']tailwindcss\\/base[\"']$",
    dialect = JavaScript
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^[\"']tailwindcss\\/base[\"']$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^~(\\/|\\\\)", dialect = JavaScript);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^~(\\/|\\\\)", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^\\/windows\\/([A-Z])\\/", dialect = JavaScript);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^\\/windows\\/([A-Z])\\/", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^\\.[/\\\\]", dialect = JavaScript);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^\\.[/\\\\]", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^\\.hooks[\\\\/]", dialect = JavaScript);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^\\.hooks[\\\\/]", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^is[A-Z]", dialect = JavaScript);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^is[A-Z]", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^-[A-Za-z]", dialect = JavaScript);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^-[A-Za-z]", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 11684usize,
        id: "8e6d5307d1478d6a",
        pattern: "^[yt]$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/manual/resources/tools/geo-picking/shapefile.js",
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
        index: 11135usize,
        id: "a0c5ad34fc4639d3",
        pattern: "^[:;{]$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/no-console.js",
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
        index: 11180usize,
        id: "b2facf93026a2d8d",
        pattern: "^[A-Za-z0-9]$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/editor/js/Sidebar.Settings.Shortcuts.js",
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
        index: 10960usize,
        id: "b613a8ac289225e5",
        pattern: "^[*xX]$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/util/semver.js",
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
        index: 10958usize,
        id: "bf7880c18f7f5968",
        pattern: "^[)\\]}>*]$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/keyword-spacing.js",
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
        index: 10959usize,
        id: "ce9d715b11e987b8",
        pattern: "^[)\\]}>]$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/keyword-spacing.js",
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
        index: 10984usize,
        id: "ec63c51289be8710",
        pattern: "^[-+*/]$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-upgrade/src/codemods/template/migrate-theme-to-var.ts",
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
        index: 11625usize,
        id: "28d66c034f5cf659",
        pattern: "^[a-z]:",
        engine: "ECMAScript RegExp",
        url: "https://github.com/rollup/rollup/blob/34b8b924c815ec9413d7821f6fd54cc615584a51/src/utils/sanitizeFileName.ts",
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
        index: 11666usize,
        id: "420bf86e0c7d9771",
        pattern: "^[ab]\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/arborist/lib/patch.js",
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
        index: 11553usize,
        id: "571b8fb57e2df7a9",
        pattern: "^[a-zA-Z]:",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/utils/stackTrace.ts",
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
        index: 11199usize,
        id: "a8dca2a455373209",
        pattern: "^[A-Za-z]:\\\\",
        engine: "ECMAScript RegExp",
        url: "https://github.com/rollup/rollup/blob/34b8b924c815ec9413d7821f6fd54cc615584a51/cli/run/commandPlugins.ts",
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
        index: 11156usize,
        id: "d28d336923b93c59",
        pattern: "^[A-Z]:",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/installing/deps-resolver/src/updateProjectManifest.ts",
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
        index: 11194usize,
        id: "f1925266e775df69",
        pattern: "^[A-Za-z]:",
        engine: "ECMAScript RegExp",
        url: "https://github.com/rollup/rollup/blob/34b8b924c815ec9413d7821f6fd54cc615584a51/browser/src/path.ts",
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
        index: 11626usize,
        id: "c150069fdaf6d667",
        pattern: "^[a-z]:$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/worker/src/index.ts",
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
        index: 11629usize,
        id: "15915fd990368af2",
        pattern: "^[a-z]:[\\\\/]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/util/identifier.js",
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
        index: 10940usize,
        id: "25c2dd35b61eca8b",
        pattern: "^[\"']tailwindcss\\/components[\"']",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-upgrade/src/codemods/css/migrate-missing-layers.ts",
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
        index: 10938usize,
        id: "3492682df98f1d6a",
        pattern: "^[\"']tailwindcss\\/base[\"']",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-upgrade/src/codemods/css/migrate-missing-layers.ts",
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
        index: 11555usize,
        id: "6e12a97021698e92",
        pattern: "^[a-zA-Z]:[/\\\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/rollup/rollup/blob/34b8b924c815ec9413d7821f6fd54cc615584a51/src/Chunk.ts",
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
        index: 11198usize,
        id: "9d00dfb63fc747a2",
        pattern: "^[A-Za-z]:[\\\\/]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/dashboard/src/sessionSidebar.tsx",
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
    support::Entry {
        local: 19usize,
        index: 10943usize,
        id: "aab8199504953a4b",
        pattern: "^[\"']tailwindcss\\/utilities[\"']",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-upgrade/src/codemods/css/migrate-missing-layers.ts",
        dialect: "javascript",
        native: Some(native_count_19),
        rust: Some(rust_count_19),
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
        local: 20usize,
        index: 11627usize,
        id: "b913b256c35b6ae2",
        pattern: "^[a-z]:[/\\\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/global/commands/src/globalAdd.ts",
        dialect: "javascript",
        native: Some(native_count_20),
        rust: Some(rust_count_20),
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
        local: 21usize,
        index: 10936usize,
        id: "d02e87fb0d5fc0c2",
        pattern: "^[\"']tailwindcss[\"']",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-upgrade/src/codemods/css/analyze.ts",
        dialect: "javascript",
        native: Some(native_count_21),
        rust: Some(rust_count_21),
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
        local: 22usize,
        index: 10941usize,
        id: "48e891447652675d",
        pattern: "^[\"']tailwindcss\\/components[\"']$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-upgrade/src/codemods/css/migrate-tailwind-directives.ts",
        dialect: "javascript",
        native: Some(native_count_22),
        rust: Some(rust_count_22),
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
        local: 23usize,
        index: 10942usize,
        id: "9b650d0c0d43d4e6",
        pattern: "^[\"']tailwindcss\\/tailwind\\.css[\"']$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-upgrade/src/codemods/css/migrate-tailwind-directives.ts",
        dialect: "javascript",
        native: Some(native_count_23),
        rust: Some(rust_count_23),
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
        local: 24usize,
        index: 10944usize,
        id: "ac0de736c9924a9d",
        pattern: "^[\"']tailwindcss\\/utilities[\"']$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-upgrade/src/codemods/css/migrate-tailwind-directives.ts",
        dialect: "javascript",
        native: Some(native_count_24),
        rust: Some(rust_count_24),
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
        local: 25usize,
        index: 10939usize,
        id: "e3e4541f0e2ecb8a",
        pattern: "^[\"']tailwindcss\\/base[\"']$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-upgrade/src/codemods/css/migrate-tailwind-directives.ts",
        dialect: "javascript",
        native: Some(native_count_25),
        rust: Some(rust_count_25),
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
        local: 26usize,
        index: 12970usize,
        id: "9981c7195f628499",
        pattern: "^~(\\/|\\\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/config/lib/parse-field.js",
        dialect: "javascript",
        native: Some(native_count_26),
        rust: Some(rust_count_26),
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
        local: 27usize,
        index: 11847usize,
        id: "dc70385df5e6cad8",
        pattern: "^\\/windows\\/([A-Z])\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/utils.ts",
        dialect: "javascript",
        native: Some(native_count_27),
        rust: Some(rust_count_27),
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
        local: 28usize,
        index: 11782usize,
        id: "089a70af4a375670",
        pattern: "^\\.[/\\\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/fs/packlist/src/index.ts",
        dialect: "javascript",
        native: Some(native_count_28),
        rust: Some(rust_count_28),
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
        local: 29usize,
        index: 11799usize,
        id: "0d963ca0549d46a6",
        pattern: "^\\.hooks[\\\\/]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/building/pkg-requires-build/src/index.ts",
        dialect: "javascript",
        native: Some(native_count_29),
        rust: Some(rust_count_29),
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
        local: 30usize,
        index: 12684usize,
        id: "6c95a4d395a47829",
        pattern: "^is[A-Z]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/axios/axios/blob/84a9f3b9a4f3244b8c8e818f557d64c7b964fb25/lib/helpers/toFormData.js",
        dialect: "javascript",
        native: Some(native_count_30),
        rust: Some(rust_count_30),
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
        local: 31usize,
        index: 10357usize,
        id: "827ae6811e99e364",
        pattern: "^-[A-Za-z]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright-core/src/tools/cli-client/minimist.ts",
        dialect: "javascript",
        native: Some(native_count_31),
        rust: Some(rust_count_31),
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
    fn setup_rust_8e6d5307d1478d6a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8E6D5307D1478D6A, GROUP_NAME, "count_rust_yt_8e6d5307d1478d6a")]
    #[bench::empty(args = (0usize), setup = setup_rust_8e6d5307d1478d6a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8e6d5307d1478d6a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8e6d5307d1478d6a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8e6d5307d1478d6a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8e6d5307d1478d6a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8e6d5307d1478d6a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8e6d5307d1478d6a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8e6d5307d1478d6a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8e6d5307d1478d6a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8e6d5307d1478d6a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8e6d5307d1478d6a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8e6d5307d1478d6a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8e6d5307d1478d6a)]
    fn rust_8e6d5307d1478d6a(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8e6d5307d1478d6a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8e6d5307d1478d6a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8E6D5307D1478D6A,
        GROUP_NAME,
        "count_rust_yt_8e6d5307d1478d6a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8e6d5307d1478d6a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8e6d5307d1478d6a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8e6d5307d1478d6a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8e6d5307d1478d6a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8e6d5307d1478d6a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8e6d5307d1478d6a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8e6d5307d1478d6a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8e6d5307d1478d6a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8e6d5307d1478d6a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8e6d5307d1478d6a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8e6d5307d1478d6a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8e6d5307d1478d6a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8e6d5307d1478d6a)]
    fn reference_8e6d5307d1478d6a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8e6d5307d1478d6a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a0c5ad34fc4639d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A0C5AD34FC4639D3,
        GROUP_NAME,
        "count_rust_pattern_a0c5ad34fc4639d3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a0c5ad34fc4639d3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a0c5ad34fc4639d3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a0c5ad34fc4639d3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a0c5ad34fc4639d3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a0c5ad34fc4639d3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a0c5ad34fc4639d3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a0c5ad34fc4639d3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a0c5ad34fc4639d3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a0c5ad34fc4639d3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a0c5ad34fc4639d3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a0c5ad34fc4639d3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a0c5ad34fc4639d3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a0c5ad34fc4639d3)]
    fn rust_a0c5ad34fc4639d3(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a0c5ad34fc4639d3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a0c5ad34fc4639d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A0C5AD34FC4639D3,
        GROUP_NAME,
        "count_rust_pattern_a0c5ad34fc4639d3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a0c5ad34fc4639d3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a0c5ad34fc4639d3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a0c5ad34fc4639d3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a0c5ad34fc4639d3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a0c5ad34fc4639d3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a0c5ad34fc4639d3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a0c5ad34fc4639d3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a0c5ad34fc4639d3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a0c5ad34fc4639d3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a0c5ad34fc4639d3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a0c5ad34fc4639d3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a0c5ad34fc4639d3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a0c5ad34fc4639d3)]
    fn reference_a0c5ad34fc4639d3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a0c5ad34fc4639d3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b2facf93026a2d8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B2FACF93026A2D8D,
        GROUP_NAME,
        "count_rust_a_za_z0_9_b2facf93026a2d8d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b2facf93026a2d8d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b2facf93026a2d8d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b2facf93026a2d8d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b2facf93026a2d8d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b2facf93026a2d8d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b2facf93026a2d8d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b2facf93026a2d8d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b2facf93026a2d8d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b2facf93026a2d8d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b2facf93026a2d8d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b2facf93026a2d8d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b2facf93026a2d8d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b2facf93026a2d8d)]
    fn rust_b2facf93026a2d8d(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b2facf93026a2d8d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b2facf93026a2d8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B2FACF93026A2D8D,
        GROUP_NAME,
        "count_rust_a_za_z0_9_b2facf93026a2d8d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b2facf93026a2d8d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b2facf93026a2d8d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b2facf93026a2d8d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b2facf93026a2d8d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b2facf93026a2d8d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b2facf93026a2d8d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b2facf93026a2d8d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b2facf93026a2d8d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b2facf93026a2d8d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b2facf93026a2d8d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b2facf93026a2d8d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b2facf93026a2d8d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b2facf93026a2d8d)]
    fn reference_b2facf93026a2d8d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b2facf93026a2d8d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b613a8ac289225e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B613A8AC289225E5, GROUP_NAME, "count_rust_xx_b613a8ac289225e5")]
    #[bench::empty(args = (0usize), setup = setup_rust_b613a8ac289225e5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b613a8ac289225e5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b613a8ac289225e5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b613a8ac289225e5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b613a8ac289225e5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b613a8ac289225e5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b613a8ac289225e5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b613a8ac289225e5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b613a8ac289225e5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b613a8ac289225e5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b613a8ac289225e5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b613a8ac289225e5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b613a8ac289225e5)]
    fn rust_b613a8ac289225e5(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b613a8ac289225e5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b613a8ac289225e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B613A8AC289225E5,
        GROUP_NAME,
        "count_rust_xx_b613a8ac289225e5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b613a8ac289225e5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b613a8ac289225e5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b613a8ac289225e5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b613a8ac289225e5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b613a8ac289225e5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b613a8ac289225e5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b613a8ac289225e5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b613a8ac289225e5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b613a8ac289225e5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b613a8ac289225e5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b613a8ac289225e5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b613a8ac289225e5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b613a8ac289225e5)]
    fn reference_b613a8ac289225e5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b613a8ac289225e5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bf7880c18f7f5968(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BF7880C18F7F5968,
        GROUP_NAME,
        "count_rust_pattern_bf7880c18f7f5968"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bf7880c18f7f5968)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bf7880c18f7f5968)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bf7880c18f7f5968)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bf7880c18f7f5968)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bf7880c18f7f5968)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bf7880c18f7f5968)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bf7880c18f7f5968)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bf7880c18f7f5968)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bf7880c18f7f5968)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bf7880c18f7f5968)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bf7880c18f7f5968)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bf7880c18f7f5968)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bf7880c18f7f5968)]
    fn rust_bf7880c18f7f5968(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bf7880c18f7f5968"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bf7880c18f7f5968(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BF7880C18F7F5968,
        GROUP_NAME,
        "count_rust_pattern_bf7880c18f7f5968"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bf7880c18f7f5968)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bf7880c18f7f5968)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bf7880c18f7f5968)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bf7880c18f7f5968)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bf7880c18f7f5968)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bf7880c18f7f5968)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bf7880c18f7f5968)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bf7880c18f7f5968)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bf7880c18f7f5968)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bf7880c18f7f5968)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bf7880c18f7f5968)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bf7880c18f7f5968)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bf7880c18f7f5968)]
    fn reference_bf7880c18f7f5968(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bf7880c18f7f5968"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ce9d715b11e987b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CE9D715B11E987B8,
        GROUP_NAME,
        "count_rust_pattern_ce9d715b11e987b8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ce9d715b11e987b8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ce9d715b11e987b8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ce9d715b11e987b8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ce9d715b11e987b8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ce9d715b11e987b8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ce9d715b11e987b8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ce9d715b11e987b8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ce9d715b11e987b8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ce9d715b11e987b8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ce9d715b11e987b8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ce9d715b11e987b8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ce9d715b11e987b8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ce9d715b11e987b8)]
    fn rust_ce9d715b11e987b8(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ce9d715b11e987b8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ce9d715b11e987b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CE9D715B11E987B8,
        GROUP_NAME,
        "count_rust_pattern_ce9d715b11e987b8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ce9d715b11e987b8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ce9d715b11e987b8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ce9d715b11e987b8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ce9d715b11e987b8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ce9d715b11e987b8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ce9d715b11e987b8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ce9d715b11e987b8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ce9d715b11e987b8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ce9d715b11e987b8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ce9d715b11e987b8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ce9d715b11e987b8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ce9d715b11e987b8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ce9d715b11e987b8)]
    fn reference_ce9d715b11e987b8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ce9d715b11e987b8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ec63c51289be8710(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EC63C51289BE8710,
        GROUP_NAME,
        "count_rust_pattern_ec63c51289be8710"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ec63c51289be8710)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ec63c51289be8710)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ec63c51289be8710)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ec63c51289be8710)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ec63c51289be8710)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ec63c51289be8710)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ec63c51289be8710)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ec63c51289be8710)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ec63c51289be8710)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ec63c51289be8710)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ec63c51289be8710)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ec63c51289be8710)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ec63c51289be8710)]
    fn rust_ec63c51289be8710(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ec63c51289be8710"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ec63c51289be8710(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EC63C51289BE8710,
        GROUP_NAME,
        "count_rust_pattern_ec63c51289be8710"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ec63c51289be8710)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ec63c51289be8710)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ec63c51289be8710)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ec63c51289be8710)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ec63c51289be8710)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ec63c51289be8710)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ec63c51289be8710)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ec63c51289be8710)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ec63c51289be8710)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ec63c51289be8710)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ec63c51289be8710)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ec63c51289be8710)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ec63c51289be8710)]
    fn reference_ec63c51289be8710(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ec63c51289be8710"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_28d66c034f5cf659(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_28D66C034F5CF659, GROUP_NAME, "count_rust_a_z_28d66c034f5cf659")]
    #[bench::empty(args = (0usize), setup = setup_rust_28d66c034f5cf659)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_28d66c034f5cf659)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_28d66c034f5cf659)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_28d66c034f5cf659)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_28d66c034f5cf659)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_28d66c034f5cf659)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_28d66c034f5cf659)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_28d66c034f5cf659)]
    #[bench::space_run(args = (8usize), setup = setup_rust_28d66c034f5cf659)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_28d66c034f5cf659)]
    #[bench::alternating(args = (10usize), setup = setup_rust_28d66c034f5cf659)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_28d66c034f5cf659)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_28d66c034f5cf659)]
    fn rust_28d66c034f5cf659(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_28d66c034f5cf659"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_28d66c034f5cf659(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_28D66C034F5CF659,
        GROUP_NAME,
        "count_rust_a_z_28d66c034f5cf659"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_28d66c034f5cf659)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_28d66c034f5cf659)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_28d66c034f5cf659)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_28d66c034f5cf659)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_28d66c034f5cf659)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_28d66c034f5cf659)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_28d66c034f5cf659)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_28d66c034f5cf659)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_28d66c034f5cf659)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_28d66c034f5cf659)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_28d66c034f5cf659)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_28d66c034f5cf659)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_28d66c034f5cf659)]
    fn reference_28d66c034f5cf659(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_28d66c034f5cf659"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_420bf86e0c7d9771(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_420BF86E0C7D9771, GROUP_NAME, "count_rust_ab_420bf86e0c7d9771")]
    #[bench::empty(args = (0usize), setup = setup_rust_420bf86e0c7d9771)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_420bf86e0c7d9771)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_420bf86e0c7d9771)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_420bf86e0c7d9771)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_420bf86e0c7d9771)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_420bf86e0c7d9771)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_420bf86e0c7d9771)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_420bf86e0c7d9771)]
    #[bench::space_run(args = (8usize), setup = setup_rust_420bf86e0c7d9771)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_420bf86e0c7d9771)]
    #[bench::alternating(args = (10usize), setup = setup_rust_420bf86e0c7d9771)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_420bf86e0c7d9771)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_420bf86e0c7d9771)]
    fn rust_420bf86e0c7d9771(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_420bf86e0c7d9771"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_420bf86e0c7d9771(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_420BF86E0C7D9771,
        GROUP_NAME,
        "count_rust_ab_420bf86e0c7d9771"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_420bf86e0c7d9771)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_420bf86e0c7d9771)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_420bf86e0c7d9771)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_420bf86e0c7d9771)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_420bf86e0c7d9771)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_420bf86e0c7d9771)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_420bf86e0c7d9771)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_420bf86e0c7d9771)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_420bf86e0c7d9771)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_420bf86e0c7d9771)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_420bf86e0c7d9771)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_420bf86e0c7d9771)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_420bf86e0c7d9771)]
    fn reference_420bf86e0c7d9771(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_420bf86e0c7d9771"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_571b8fb57e2df7a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_571B8FB57E2DF7A9,
        GROUP_NAME,
        "count_rust_a_za_z_571b8fb57e2df7a9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_571b8fb57e2df7a9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_571b8fb57e2df7a9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_571b8fb57e2df7a9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_571b8fb57e2df7a9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_571b8fb57e2df7a9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_571b8fb57e2df7a9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_571b8fb57e2df7a9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_571b8fb57e2df7a9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_571b8fb57e2df7a9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_571b8fb57e2df7a9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_571b8fb57e2df7a9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_571b8fb57e2df7a9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_571b8fb57e2df7a9)]
    fn rust_571b8fb57e2df7a9(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_571b8fb57e2df7a9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_571b8fb57e2df7a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_571B8FB57E2DF7A9,
        GROUP_NAME,
        "count_rust_a_za_z_571b8fb57e2df7a9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_571b8fb57e2df7a9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_571b8fb57e2df7a9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_571b8fb57e2df7a9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_571b8fb57e2df7a9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_571b8fb57e2df7a9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_571b8fb57e2df7a9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_571b8fb57e2df7a9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_571b8fb57e2df7a9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_571b8fb57e2df7a9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_571b8fb57e2df7a9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_571b8fb57e2df7a9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_571b8fb57e2df7a9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_571b8fb57e2df7a9)]
    fn reference_571b8fb57e2df7a9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_571b8fb57e2df7a9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a8dca2a455373209(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A8DCA2A455373209,
        GROUP_NAME,
        "count_rust_a_za_z_a8dca2a455373209"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a8dca2a455373209)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a8dca2a455373209)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a8dca2a455373209)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a8dca2a455373209)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a8dca2a455373209)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a8dca2a455373209)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a8dca2a455373209)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a8dca2a455373209)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a8dca2a455373209)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a8dca2a455373209)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a8dca2a455373209)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a8dca2a455373209)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a8dca2a455373209)]
    fn rust_a8dca2a455373209(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a8dca2a455373209"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a8dca2a455373209(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A8DCA2A455373209,
        GROUP_NAME,
        "count_rust_a_za_z_a8dca2a455373209"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a8dca2a455373209)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a8dca2a455373209)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a8dca2a455373209)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a8dca2a455373209)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a8dca2a455373209)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a8dca2a455373209)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a8dca2a455373209)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a8dca2a455373209)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a8dca2a455373209)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a8dca2a455373209)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a8dca2a455373209)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a8dca2a455373209)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a8dca2a455373209)]
    fn reference_a8dca2a455373209(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a8dca2a455373209"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d28d336923b93c59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D28D336923B93C59, GROUP_NAME, "count_rust_a_z_d28d336923b93c59")]
    #[bench::empty(args = (0usize), setup = setup_rust_d28d336923b93c59)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d28d336923b93c59)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d28d336923b93c59)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d28d336923b93c59)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d28d336923b93c59)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d28d336923b93c59)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d28d336923b93c59)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d28d336923b93c59)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d28d336923b93c59)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d28d336923b93c59)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d28d336923b93c59)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d28d336923b93c59)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d28d336923b93c59)]
    fn rust_d28d336923b93c59(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d28d336923b93c59"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d28d336923b93c59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D28D336923B93C59,
        GROUP_NAME,
        "count_rust_a_z_d28d336923b93c59"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d28d336923b93c59)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d28d336923b93c59)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d28d336923b93c59)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d28d336923b93c59)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d28d336923b93c59)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d28d336923b93c59)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d28d336923b93c59)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d28d336923b93c59)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d28d336923b93c59)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d28d336923b93c59)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d28d336923b93c59)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d28d336923b93c59)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d28d336923b93c59)]
    fn reference_d28d336923b93c59(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d28d336923b93c59"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f1925266e775df69(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F1925266E775DF69,
        GROUP_NAME,
        "count_rust_a_za_z_f1925266e775df69"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f1925266e775df69)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f1925266e775df69)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f1925266e775df69)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f1925266e775df69)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f1925266e775df69)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f1925266e775df69)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f1925266e775df69)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f1925266e775df69)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f1925266e775df69)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f1925266e775df69)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f1925266e775df69)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f1925266e775df69)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f1925266e775df69)]
    fn rust_f1925266e775df69(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f1925266e775df69"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f1925266e775df69(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F1925266E775DF69,
        GROUP_NAME,
        "count_rust_a_za_z_f1925266e775df69"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f1925266e775df69)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f1925266e775df69)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f1925266e775df69)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f1925266e775df69)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f1925266e775df69)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f1925266e775df69)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f1925266e775df69)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f1925266e775df69)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f1925266e775df69)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f1925266e775df69)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f1925266e775df69)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f1925266e775df69)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f1925266e775df69)]
    fn reference_f1925266e775df69(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f1925266e775df69"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c150069fdaf6d667(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C150069FDAF6D667, GROUP_NAME, "count_rust_a_z_c150069fdaf6d667")]
    #[bench::empty(args = (0usize), setup = setup_rust_c150069fdaf6d667)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c150069fdaf6d667)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c150069fdaf6d667)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c150069fdaf6d667)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c150069fdaf6d667)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c150069fdaf6d667)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c150069fdaf6d667)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c150069fdaf6d667)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c150069fdaf6d667)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c150069fdaf6d667)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c150069fdaf6d667)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c150069fdaf6d667)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c150069fdaf6d667)]
    fn rust_c150069fdaf6d667(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c150069fdaf6d667"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c150069fdaf6d667(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C150069FDAF6D667,
        GROUP_NAME,
        "count_rust_a_z_c150069fdaf6d667"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c150069fdaf6d667)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c150069fdaf6d667)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c150069fdaf6d667)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c150069fdaf6d667)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c150069fdaf6d667)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c150069fdaf6d667)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c150069fdaf6d667)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c150069fdaf6d667)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c150069fdaf6d667)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c150069fdaf6d667)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c150069fdaf6d667)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c150069fdaf6d667)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c150069fdaf6d667)]
    fn reference_c150069fdaf6d667(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c150069fdaf6d667"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_15915fd990368af2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_15915FD990368AF2, GROUP_NAME, "count_rust_a_z_15915fd990368af2")]
    #[bench::empty(args = (0usize), setup = setup_rust_15915fd990368af2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_15915fd990368af2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_15915fd990368af2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_15915fd990368af2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_15915fd990368af2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_15915fd990368af2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_15915fd990368af2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_15915fd990368af2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_15915fd990368af2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_15915fd990368af2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_15915fd990368af2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_15915fd990368af2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_15915fd990368af2)]
    fn rust_15915fd990368af2(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_15915fd990368af2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_15915fd990368af2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_15915FD990368AF2,
        GROUP_NAME,
        "count_rust_a_z_15915fd990368af2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_15915fd990368af2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_15915fd990368af2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_15915fd990368af2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_15915fd990368af2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_15915fd990368af2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_15915fd990368af2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_15915fd990368af2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_15915fd990368af2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_15915fd990368af2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_15915fd990368af2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_15915fd990368af2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_15915fd990368af2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_15915fd990368af2)]
    fn reference_15915fd990368af2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_15915fd990368af2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_25c2dd35b61eca8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_25C2DD35B61ECA8B,
        GROUP_NAME,
        "count_rust_tailwindcss_components_25c2dd35b61eca8b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_25c2dd35b61eca8b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_25c2dd35b61eca8b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_25c2dd35b61eca8b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_25c2dd35b61eca8b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_25c2dd35b61eca8b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_25c2dd35b61eca8b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_25c2dd35b61eca8b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_25c2dd35b61eca8b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_25c2dd35b61eca8b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_25c2dd35b61eca8b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_25c2dd35b61eca8b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_25c2dd35b61eca8b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_25c2dd35b61eca8b)]
    fn rust_25c2dd35b61eca8b(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_25c2dd35b61eca8b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_25c2dd35b61eca8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_25C2DD35B61ECA8B,
        GROUP_NAME,
        "count_rust_tailwindcss_components_25c2dd35b61eca8b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_25c2dd35b61eca8b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_25c2dd35b61eca8b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_25c2dd35b61eca8b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_25c2dd35b61eca8b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_25c2dd35b61eca8b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_25c2dd35b61eca8b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_25c2dd35b61eca8b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_25c2dd35b61eca8b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_25c2dd35b61eca8b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_25c2dd35b61eca8b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_25c2dd35b61eca8b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_25c2dd35b61eca8b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_25c2dd35b61eca8b)]
    fn reference_25c2dd35b61eca8b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_25c2dd35b61eca8b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3492682df98f1d6a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3492682DF98F1D6A,
        GROUP_NAME,
        "count_rust_tailwindcss_base_3492682df98f1d6a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3492682df98f1d6a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3492682df98f1d6a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3492682df98f1d6a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3492682df98f1d6a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3492682df98f1d6a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3492682df98f1d6a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3492682df98f1d6a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3492682df98f1d6a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3492682df98f1d6a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3492682df98f1d6a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3492682df98f1d6a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3492682df98f1d6a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3492682df98f1d6a)]
    fn rust_3492682df98f1d6a(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3492682df98f1d6a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3492682df98f1d6a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3492682DF98F1D6A,
        GROUP_NAME,
        "count_rust_tailwindcss_base_3492682df98f1d6a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3492682df98f1d6a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3492682df98f1d6a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3492682df98f1d6a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3492682df98f1d6a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3492682df98f1d6a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3492682df98f1d6a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3492682df98f1d6a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3492682df98f1d6a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3492682df98f1d6a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3492682df98f1d6a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3492682df98f1d6a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3492682df98f1d6a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3492682df98f1d6a)]
    fn reference_3492682df98f1d6a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3492682df98f1d6a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6e12a97021698e92(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6E12A97021698E92,
        GROUP_NAME,
        "count_rust_a_za_z_6e12a97021698e92"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6e12a97021698e92)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6e12a97021698e92)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6e12a97021698e92)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6e12a97021698e92)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6e12a97021698e92)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6e12a97021698e92)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6e12a97021698e92)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6e12a97021698e92)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6e12a97021698e92)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6e12a97021698e92)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6e12a97021698e92)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6e12a97021698e92)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6e12a97021698e92)]
    fn rust_6e12a97021698e92(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6e12a97021698e92"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6e12a97021698e92(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6E12A97021698E92,
        GROUP_NAME,
        "count_rust_a_za_z_6e12a97021698e92"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6e12a97021698e92)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6e12a97021698e92)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6e12a97021698e92)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6e12a97021698e92)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6e12a97021698e92)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6e12a97021698e92)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6e12a97021698e92)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6e12a97021698e92)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6e12a97021698e92)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6e12a97021698e92)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6e12a97021698e92)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6e12a97021698e92)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6e12a97021698e92)]
    fn reference_6e12a97021698e92(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6e12a97021698e92"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9d00dfb63fc747a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9D00DFB63FC747A2,
        GROUP_NAME,
        "count_rust_a_za_z_9d00dfb63fc747a2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9d00dfb63fc747a2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9d00dfb63fc747a2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9d00dfb63fc747a2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9d00dfb63fc747a2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9d00dfb63fc747a2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9d00dfb63fc747a2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9d00dfb63fc747a2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9d00dfb63fc747a2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9d00dfb63fc747a2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9d00dfb63fc747a2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9d00dfb63fc747a2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9d00dfb63fc747a2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9d00dfb63fc747a2)]
    fn rust_9d00dfb63fc747a2(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9d00dfb63fc747a2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9d00dfb63fc747a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9D00DFB63FC747A2,
        GROUP_NAME,
        "count_rust_a_za_z_9d00dfb63fc747a2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9d00dfb63fc747a2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9d00dfb63fc747a2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9d00dfb63fc747a2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9d00dfb63fc747a2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9d00dfb63fc747a2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9d00dfb63fc747a2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9d00dfb63fc747a2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9d00dfb63fc747a2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9d00dfb63fc747a2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9d00dfb63fc747a2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9d00dfb63fc747a2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9d00dfb63fc747a2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9d00dfb63fc747a2)]
    fn reference_9d00dfb63fc747a2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9d00dfb63fc747a2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aab8199504953a4b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AAB8199504953A4B,
        GROUP_NAME,
        "count_rust_tailwindcss_utilities_aab8199504953a4b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_aab8199504953a4b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aab8199504953a4b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aab8199504953a4b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aab8199504953a4b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aab8199504953a4b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aab8199504953a4b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aab8199504953a4b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aab8199504953a4b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aab8199504953a4b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aab8199504953a4b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aab8199504953a4b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aab8199504953a4b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aab8199504953a4b)]
    fn rust_aab8199504953a4b(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aab8199504953a4b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aab8199504953a4b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AAB8199504953A4B,
        GROUP_NAME,
        "count_rust_tailwindcss_utilities_aab8199504953a4b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aab8199504953a4b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aab8199504953a4b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aab8199504953a4b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aab8199504953a4b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aab8199504953a4b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aab8199504953a4b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aab8199504953a4b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aab8199504953a4b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aab8199504953a4b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aab8199504953a4b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aab8199504953a4b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aab8199504953a4b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aab8199504953a4b)]
    fn reference_aab8199504953a4b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aab8199504953a4b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b913b256c35b6ae2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B913B256C35B6AE2, GROUP_NAME, "count_rust_a_z_b913b256c35b6ae2")]
    #[bench::empty(args = (0usize), setup = setup_rust_b913b256c35b6ae2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b913b256c35b6ae2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b913b256c35b6ae2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b913b256c35b6ae2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b913b256c35b6ae2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b913b256c35b6ae2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b913b256c35b6ae2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b913b256c35b6ae2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b913b256c35b6ae2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b913b256c35b6ae2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b913b256c35b6ae2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b913b256c35b6ae2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b913b256c35b6ae2)]
    fn rust_b913b256c35b6ae2(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b913b256c35b6ae2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b913b256c35b6ae2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B913B256C35B6AE2,
        GROUP_NAME,
        "count_rust_a_z_b913b256c35b6ae2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b913b256c35b6ae2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b913b256c35b6ae2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b913b256c35b6ae2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b913b256c35b6ae2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b913b256c35b6ae2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b913b256c35b6ae2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b913b256c35b6ae2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b913b256c35b6ae2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b913b256c35b6ae2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b913b256c35b6ae2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b913b256c35b6ae2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b913b256c35b6ae2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b913b256c35b6ae2)]
    fn reference_b913b256c35b6ae2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b913b256c35b6ae2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d02e87fb0d5fc0c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D02E87FB0D5FC0C2,
        GROUP_NAME,
        "count_rust_tailwindcss_d02e87fb0d5fc0c2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d02e87fb0d5fc0c2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d02e87fb0d5fc0c2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d02e87fb0d5fc0c2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d02e87fb0d5fc0c2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d02e87fb0d5fc0c2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d02e87fb0d5fc0c2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d02e87fb0d5fc0c2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d02e87fb0d5fc0c2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d02e87fb0d5fc0c2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d02e87fb0d5fc0c2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d02e87fb0d5fc0c2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d02e87fb0d5fc0c2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d02e87fb0d5fc0c2)]
    fn rust_d02e87fb0d5fc0c2(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d02e87fb0d5fc0c2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d02e87fb0d5fc0c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D02E87FB0D5FC0C2,
        GROUP_NAME,
        "count_rust_tailwindcss_d02e87fb0d5fc0c2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d02e87fb0d5fc0c2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d02e87fb0d5fc0c2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d02e87fb0d5fc0c2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d02e87fb0d5fc0c2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d02e87fb0d5fc0c2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d02e87fb0d5fc0c2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d02e87fb0d5fc0c2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d02e87fb0d5fc0c2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d02e87fb0d5fc0c2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d02e87fb0d5fc0c2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d02e87fb0d5fc0c2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d02e87fb0d5fc0c2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d02e87fb0d5fc0c2)]
    fn reference_d02e87fb0d5fc0c2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d02e87fb0d5fc0c2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_48e891447652675d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_48E891447652675D,
        GROUP_NAME,
        "count_rust_tailwindcss_components_48e891447652675d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_48e891447652675d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_48e891447652675d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_48e891447652675d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_48e891447652675d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_48e891447652675d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_48e891447652675d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_48e891447652675d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_48e891447652675d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_48e891447652675d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_48e891447652675d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_48e891447652675d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_48e891447652675d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_48e891447652675d)]
    fn rust_48e891447652675d(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_48e891447652675d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_48e891447652675d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_48E891447652675D,
        GROUP_NAME,
        "count_rust_tailwindcss_components_48e891447652675d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_48e891447652675d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_48e891447652675d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_48e891447652675d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_48e891447652675d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_48e891447652675d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_48e891447652675d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_48e891447652675d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_48e891447652675d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_48e891447652675d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_48e891447652675d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_48e891447652675d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_48e891447652675d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_48e891447652675d)]
    fn reference_48e891447652675d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_48e891447652675d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9b650d0c0d43d4e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9B650D0C0D43D4E6,
        GROUP_NAME,
        "count_rust_tailwindcss_tailwind_css_9b650d0c0d43d4e6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9b650d0c0d43d4e6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9b650d0c0d43d4e6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9b650d0c0d43d4e6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9b650d0c0d43d4e6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9b650d0c0d43d4e6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9b650d0c0d43d4e6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9b650d0c0d43d4e6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9b650d0c0d43d4e6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9b650d0c0d43d4e6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9b650d0c0d43d4e6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9b650d0c0d43d4e6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9b650d0c0d43d4e6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9b650d0c0d43d4e6)]
    fn rust_9b650d0c0d43d4e6(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9b650d0c0d43d4e6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9b650d0c0d43d4e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9B650D0C0D43D4E6,
        GROUP_NAME,
        "count_rust_tailwindcss_tailwind_css_9b650d0c0d43d4e6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9b650d0c0d43d4e6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9b650d0c0d43d4e6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9b650d0c0d43d4e6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9b650d0c0d43d4e6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9b650d0c0d43d4e6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9b650d0c0d43d4e6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9b650d0c0d43d4e6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9b650d0c0d43d4e6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9b650d0c0d43d4e6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9b650d0c0d43d4e6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9b650d0c0d43d4e6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9b650d0c0d43d4e6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9b650d0c0d43d4e6)]
    fn reference_9b650d0c0d43d4e6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9b650d0c0d43d4e6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ac0de736c9924a9d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AC0DE736C9924A9D,
        GROUP_NAME,
        "count_rust_tailwindcss_utilities_ac0de736c9924a9d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ac0de736c9924a9d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ac0de736c9924a9d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ac0de736c9924a9d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ac0de736c9924a9d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ac0de736c9924a9d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ac0de736c9924a9d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ac0de736c9924a9d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ac0de736c9924a9d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ac0de736c9924a9d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ac0de736c9924a9d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ac0de736c9924a9d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ac0de736c9924a9d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ac0de736c9924a9d)]
    fn rust_ac0de736c9924a9d(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ac0de736c9924a9d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ac0de736c9924a9d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AC0DE736C9924A9D,
        GROUP_NAME,
        "count_rust_tailwindcss_utilities_ac0de736c9924a9d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ac0de736c9924a9d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ac0de736c9924a9d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ac0de736c9924a9d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ac0de736c9924a9d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ac0de736c9924a9d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ac0de736c9924a9d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ac0de736c9924a9d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ac0de736c9924a9d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ac0de736c9924a9d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ac0de736c9924a9d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ac0de736c9924a9d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ac0de736c9924a9d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ac0de736c9924a9d)]
    fn reference_ac0de736c9924a9d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ac0de736c9924a9d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e3e4541f0e2ecb8a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E3E4541F0E2ECB8A,
        GROUP_NAME,
        "count_rust_tailwindcss_base_e3e4541f0e2ecb8a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e3e4541f0e2ecb8a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e3e4541f0e2ecb8a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e3e4541f0e2ecb8a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e3e4541f0e2ecb8a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e3e4541f0e2ecb8a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e3e4541f0e2ecb8a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e3e4541f0e2ecb8a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e3e4541f0e2ecb8a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e3e4541f0e2ecb8a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e3e4541f0e2ecb8a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e3e4541f0e2ecb8a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e3e4541f0e2ecb8a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e3e4541f0e2ecb8a)]
    fn rust_e3e4541f0e2ecb8a(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e3e4541f0e2ecb8a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e3e4541f0e2ecb8a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E3E4541F0E2ECB8A,
        GROUP_NAME,
        "count_rust_tailwindcss_base_e3e4541f0e2ecb8a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e3e4541f0e2ecb8a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e3e4541f0e2ecb8a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e3e4541f0e2ecb8a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e3e4541f0e2ecb8a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e3e4541f0e2ecb8a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e3e4541f0e2ecb8a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e3e4541f0e2ecb8a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e3e4541f0e2ecb8a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e3e4541f0e2ecb8a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e3e4541f0e2ecb8a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e3e4541f0e2ecb8a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e3e4541f0e2ecb8a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e3e4541f0e2ecb8a)]
    fn reference_e3e4541f0e2ecb8a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e3e4541f0e2ecb8a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9981c7195f628499(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9981C7195F628499,
        GROUP_NAME,
        "count_rust_pattern_9981c7195f628499"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9981c7195f628499)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9981c7195f628499)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9981c7195f628499)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9981c7195f628499)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9981c7195f628499)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9981c7195f628499)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9981c7195f628499)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9981c7195f628499)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9981c7195f628499)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9981c7195f628499)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9981c7195f628499)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9981c7195f628499)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9981c7195f628499)]
    fn rust_9981c7195f628499(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9981c7195f628499"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9981c7195f628499(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9981C7195F628499,
        GROUP_NAME,
        "count_rust_pattern_9981c7195f628499"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9981c7195f628499)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9981c7195f628499)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9981c7195f628499)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9981c7195f628499)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9981c7195f628499)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9981c7195f628499)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9981c7195f628499)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9981c7195f628499)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9981c7195f628499)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9981c7195f628499)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9981c7195f628499)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9981c7195f628499)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9981c7195f628499)]
    fn reference_9981c7195f628499(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9981c7195f628499"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dc70385df5e6cad8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DC70385DF5E6CAD8,
        GROUP_NAME,
        "count_rust_windows_a_z_dc70385df5e6cad8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dc70385df5e6cad8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dc70385df5e6cad8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dc70385df5e6cad8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dc70385df5e6cad8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dc70385df5e6cad8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dc70385df5e6cad8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dc70385df5e6cad8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dc70385df5e6cad8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dc70385df5e6cad8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dc70385df5e6cad8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dc70385df5e6cad8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dc70385df5e6cad8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dc70385df5e6cad8)]
    fn rust_dc70385df5e6cad8(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dc70385df5e6cad8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dc70385df5e6cad8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DC70385DF5E6CAD8,
        GROUP_NAME,
        "count_rust_windows_a_z_dc70385df5e6cad8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dc70385df5e6cad8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dc70385df5e6cad8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dc70385df5e6cad8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dc70385df5e6cad8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dc70385df5e6cad8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dc70385df5e6cad8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dc70385df5e6cad8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dc70385df5e6cad8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dc70385df5e6cad8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dc70385df5e6cad8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dc70385df5e6cad8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dc70385df5e6cad8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dc70385df5e6cad8)]
    fn reference_dc70385df5e6cad8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dc70385df5e6cad8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_089a70af4a375670(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_089A70AF4A375670,
        GROUP_NAME,
        "count_rust_pattern_089a70af4a375670"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_089a70af4a375670)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_089a70af4a375670)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_089a70af4a375670)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_089a70af4a375670)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_089a70af4a375670)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_089a70af4a375670)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_089a70af4a375670)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_089a70af4a375670)]
    #[bench::space_run(args = (8usize), setup = setup_rust_089a70af4a375670)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_089a70af4a375670)]
    #[bench::alternating(args = (10usize), setup = setup_rust_089a70af4a375670)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_089a70af4a375670)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_089a70af4a375670)]
    fn rust_089a70af4a375670(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_089a70af4a375670"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_089a70af4a375670(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_089A70AF4A375670,
        GROUP_NAME,
        "count_rust_pattern_089a70af4a375670"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_089a70af4a375670)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_089a70af4a375670)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_089a70af4a375670)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_089a70af4a375670)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_089a70af4a375670)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_089a70af4a375670)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_089a70af4a375670)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_089a70af4a375670)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_089a70af4a375670)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_089a70af4a375670)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_089a70af4a375670)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_089a70af4a375670)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_089a70af4a375670)]
    fn reference_089a70af4a375670(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_089a70af4a375670"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0d963ca0549d46a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0D963CA0549D46A6, GROUP_NAME, "count_rust_hooks_0d963ca0549d46a6")]
    #[bench::empty(args = (0usize), setup = setup_rust_0d963ca0549d46a6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0d963ca0549d46a6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0d963ca0549d46a6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0d963ca0549d46a6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0d963ca0549d46a6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0d963ca0549d46a6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0d963ca0549d46a6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0d963ca0549d46a6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0d963ca0549d46a6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0d963ca0549d46a6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0d963ca0549d46a6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0d963ca0549d46a6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0d963ca0549d46a6)]
    fn rust_0d963ca0549d46a6(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0d963ca0549d46a6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0d963ca0549d46a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0D963CA0549D46A6,
        GROUP_NAME,
        "count_rust_hooks_0d963ca0549d46a6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0d963ca0549d46a6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0d963ca0549d46a6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0d963ca0549d46a6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0d963ca0549d46a6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0d963ca0549d46a6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0d963ca0549d46a6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0d963ca0549d46a6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0d963ca0549d46a6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0d963ca0549d46a6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0d963ca0549d46a6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0d963ca0549d46a6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0d963ca0549d46a6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0d963ca0549d46a6)]
    fn reference_0d963ca0549d46a6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0d963ca0549d46a6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6c95a4d395a47829(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6C95A4D395A47829,
        GROUP_NAME,
        "count_rust_is_a_z_6c95a4d395a47829"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6c95a4d395a47829)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6c95a4d395a47829)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6c95a4d395a47829)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6c95a4d395a47829)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6c95a4d395a47829)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6c95a4d395a47829)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6c95a4d395a47829)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6c95a4d395a47829)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6c95a4d395a47829)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6c95a4d395a47829)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6c95a4d395a47829)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6c95a4d395a47829)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6c95a4d395a47829)]
    fn rust_6c95a4d395a47829(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6c95a4d395a47829"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6c95a4d395a47829(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6C95A4D395A47829,
        GROUP_NAME,
        "count_rust_is_a_z_6c95a4d395a47829"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6c95a4d395a47829)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6c95a4d395a47829)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6c95a4d395a47829)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6c95a4d395a47829)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6c95a4d395a47829)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6c95a4d395a47829)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6c95a4d395a47829)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6c95a4d395a47829)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6c95a4d395a47829)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6c95a4d395a47829)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6c95a4d395a47829)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6c95a4d395a47829)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6c95a4d395a47829)]
    fn reference_6c95a4d395a47829(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6c95a4d395a47829"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_827ae6811e99e364(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_827AE6811E99E364,
        GROUP_NAME,
        "count_rust_a_za_z_827ae6811e99e364"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_827ae6811e99e364)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_827ae6811e99e364)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_827ae6811e99e364)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_827ae6811e99e364)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_827ae6811e99e364)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_827ae6811e99e364)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_827ae6811e99e364)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_827ae6811e99e364)]
    #[bench::space_run(args = (8usize), setup = setup_rust_827ae6811e99e364)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_827ae6811e99e364)]
    #[bench::alternating(args = (10usize), setup = setup_rust_827ae6811e99e364)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_827ae6811e99e364)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_827ae6811e99e364)]
    fn rust_827ae6811e99e364(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_827ae6811e99e364"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_827ae6811e99e364(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_827AE6811E99E364,
        GROUP_NAME,
        "count_rust_a_za_z_827ae6811e99e364"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_827ae6811e99e364)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_827ae6811e99e364)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_827ae6811e99e364)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_827ae6811e99e364)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_827ae6811e99e364)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_827ae6811e99e364)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_827ae6811e99e364)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_827ae6811e99e364)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_827ae6811e99e364)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_827ae6811e99e364)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_827ae6811e99e364)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_827ae6811e99e364)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_827ae6811e99e364)]
    fn reference_827ae6811e99e364(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_827ae6811e99e364"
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
                criterion::BenchmarkId::new(RUST_8E6D5307D1478D6A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8e6d5307d1478d6a(regime);
                    bencher.iter(|| rust_8e6d5307d1478d6a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8E6D5307D1478D6A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8e6d5307d1478d6a(regime);
                    bencher.iter(|| reference_8e6d5307d1478d6a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A0C5AD34FC4639D3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a0c5ad34fc4639d3(regime);
                    bencher.iter(|| rust_a0c5ad34fc4639d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A0C5AD34FC4639D3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a0c5ad34fc4639d3(regime);
                    bencher.iter(|| reference_a0c5ad34fc4639d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B2FACF93026A2D8D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b2facf93026a2d8d(regime);
                    bencher.iter(|| rust_b2facf93026a2d8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B2FACF93026A2D8D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b2facf93026a2d8d(regime);
                    bencher.iter(|| reference_b2facf93026a2d8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B613A8AC289225E5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b613a8ac289225e5(regime);
                    bencher.iter(|| rust_b613a8ac289225e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B613A8AC289225E5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b613a8ac289225e5(regime);
                    bencher.iter(|| reference_b613a8ac289225e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BF7880C18F7F5968.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bf7880c18f7f5968(regime);
                    bencher.iter(|| rust_bf7880c18f7f5968(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BF7880C18F7F5968.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bf7880c18f7f5968(regime);
                    bencher.iter(|| reference_bf7880c18f7f5968(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CE9D715B11E987B8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ce9d715b11e987b8(regime);
                    bencher.iter(|| rust_ce9d715b11e987b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CE9D715B11E987B8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ce9d715b11e987b8(regime);
                    bencher.iter(|| reference_ce9d715b11e987b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EC63C51289BE8710.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ec63c51289be8710(regime);
                    bencher.iter(|| rust_ec63c51289be8710(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EC63C51289BE8710.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ec63c51289be8710(regime);
                    bencher.iter(|| reference_ec63c51289be8710(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_28D66C034F5CF659.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_28d66c034f5cf659(regime);
                    bencher.iter(|| rust_28d66c034f5cf659(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_28D66C034F5CF659.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_28d66c034f5cf659(regime);
                    bencher.iter(|| reference_28d66c034f5cf659(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_420BF86E0C7D9771.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_420bf86e0c7d9771(regime);
                    bencher.iter(|| rust_420bf86e0c7d9771(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_420BF86E0C7D9771.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_420bf86e0c7d9771(regime);
                    bencher.iter(|| reference_420bf86e0c7d9771(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_571B8FB57E2DF7A9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_571b8fb57e2df7a9(regime);
                    bencher.iter(|| rust_571b8fb57e2df7a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_571B8FB57E2DF7A9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_571b8fb57e2df7a9(regime);
                    bencher.iter(|| reference_571b8fb57e2df7a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A8DCA2A455373209.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a8dca2a455373209(regime);
                    bencher.iter(|| rust_a8dca2a455373209(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A8DCA2A455373209.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a8dca2a455373209(regime);
                    bencher.iter(|| reference_a8dca2a455373209(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D28D336923B93C59.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d28d336923b93c59(regime);
                    bencher.iter(|| rust_d28d336923b93c59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D28D336923B93C59.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d28d336923b93c59(regime);
                    bencher.iter(|| reference_d28d336923b93c59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F1925266E775DF69.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f1925266e775df69(regime);
                    bencher.iter(|| rust_f1925266e775df69(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F1925266E775DF69.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f1925266e775df69(regime);
                    bencher.iter(|| reference_f1925266e775df69(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C150069FDAF6D667.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c150069fdaf6d667(regime);
                    bencher.iter(|| rust_c150069fdaf6d667(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C150069FDAF6D667.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c150069fdaf6d667(regime);
                    bencher.iter(|| reference_c150069fdaf6d667(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_15915FD990368AF2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_15915fd990368af2(regime);
                    bencher.iter(|| rust_15915fd990368af2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_15915FD990368AF2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_15915fd990368af2(regime);
                    bencher.iter(|| reference_15915fd990368af2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_25C2DD35B61ECA8B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_25c2dd35b61eca8b(regime);
                    bencher.iter(|| rust_25c2dd35b61eca8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_25C2DD35B61ECA8B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_25c2dd35b61eca8b(regime);
                    bencher.iter(|| reference_25c2dd35b61eca8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3492682DF98F1D6A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3492682df98f1d6a(regime);
                    bencher.iter(|| rust_3492682df98f1d6a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3492682DF98F1D6A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3492682df98f1d6a(regime);
                    bencher.iter(|| reference_3492682df98f1d6a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6E12A97021698E92.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6e12a97021698e92(regime);
                    bencher.iter(|| rust_6e12a97021698e92(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6E12A97021698E92.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6e12a97021698e92(regime);
                    bencher.iter(|| reference_6e12a97021698e92(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9D00DFB63FC747A2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9d00dfb63fc747a2(regime);
                    bencher.iter(|| rust_9d00dfb63fc747a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9D00DFB63FC747A2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9d00dfb63fc747a2(regime);
                    bencher.iter(|| reference_9d00dfb63fc747a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AAB8199504953A4B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aab8199504953a4b(regime);
                    bencher.iter(|| rust_aab8199504953a4b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AAB8199504953A4B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aab8199504953a4b(regime);
                    bencher.iter(|| reference_aab8199504953a4b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B913B256C35B6AE2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b913b256c35b6ae2(regime);
                    bencher.iter(|| rust_b913b256c35b6ae2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B913B256C35B6AE2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b913b256c35b6ae2(regime);
                    bencher.iter(|| reference_b913b256c35b6ae2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D02E87FB0D5FC0C2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d02e87fb0d5fc0c2(regime);
                    bencher.iter(|| rust_d02e87fb0d5fc0c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D02E87FB0D5FC0C2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d02e87fb0d5fc0c2(regime);
                    bencher.iter(|| reference_d02e87fb0d5fc0c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_48E891447652675D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_48e891447652675d(regime);
                    bencher.iter(|| rust_48e891447652675d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_48E891447652675D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_48e891447652675d(regime);
                    bencher.iter(|| reference_48e891447652675d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9B650D0C0D43D4E6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9b650d0c0d43d4e6(regime);
                    bencher.iter(|| rust_9b650d0c0d43d4e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9B650D0C0D43D4E6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9b650d0c0d43d4e6(regime);
                    bencher.iter(|| reference_9b650d0c0d43d4e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AC0DE736C9924A9D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ac0de736c9924a9d(regime);
                    bencher.iter(|| rust_ac0de736c9924a9d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AC0DE736C9924A9D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ac0de736c9924a9d(regime);
                    bencher.iter(|| reference_ac0de736c9924a9d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E3E4541F0E2ECB8A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e3e4541f0e2ecb8a(regime);
                    bencher.iter(|| rust_e3e4541f0e2ecb8a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E3E4541F0E2ECB8A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e3e4541f0e2ecb8a(regime);
                    bencher.iter(|| reference_e3e4541f0e2ecb8a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9981C7195F628499.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9981c7195f628499(regime);
                    bencher.iter(|| rust_9981c7195f628499(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9981C7195F628499.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9981c7195f628499(regime);
                    bencher.iter(|| reference_9981c7195f628499(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DC70385DF5E6CAD8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dc70385df5e6cad8(regime);
                    bencher.iter(|| rust_dc70385df5e6cad8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DC70385DF5E6CAD8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dc70385df5e6cad8(regime);
                    bencher.iter(|| reference_dc70385df5e6cad8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_089A70AF4A375670.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_089a70af4a375670(regime);
                    bencher.iter(|| rust_089a70af4a375670(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_089A70AF4A375670.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_089a70af4a375670(regime);
                    bencher.iter(|| reference_089a70af4a375670(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0D963CA0549D46A6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0d963ca0549d46a6(regime);
                    bencher.iter(|| rust_0d963ca0549d46a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0D963CA0549D46A6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0d963ca0549d46a6(regime);
                    bencher.iter(|| reference_0d963ca0549d46a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6C95A4D395A47829.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6c95a4d395a47829(regime);
                    bencher.iter(|| rust_6c95a4d395a47829(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6C95A4D395A47829.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6c95a4d395a47829(regime);
                    bencher.iter(|| reference_6c95a4d395a47829(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_827AE6811E99E364.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_827ae6811e99e364(regime);
                    bencher.iter(|| rust_827ae6811e99e364(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_827AE6811E99E364.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_827ae6811e99e364(regime);
                    bencher.iter(|| reference_827ae6811e99e364(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_8E6D5307D1478D6A , REFERENCE_8E6D5307D1478D6A , RUST_A0C5AD34FC4639D3 , REFERENCE_A0C5AD34FC4639D3 , RUST_B2FACF93026A2D8D , REFERENCE_B2FACF93026A2D8D , RUST_B613A8AC289225E5 , REFERENCE_B613A8AC289225E5 , RUST_BF7880C18F7F5968 , REFERENCE_BF7880C18F7F5968 , RUST_CE9D715B11E987B8 , REFERENCE_CE9D715B11E987B8 , RUST_EC63C51289BE8710 , REFERENCE_EC63C51289BE8710 , RUST_28D66C034F5CF659 , REFERENCE_28D66C034F5CF659 , RUST_420BF86E0C7D9771 , REFERENCE_420BF86E0C7D9771 , RUST_571B8FB57E2DF7A9 , REFERENCE_571B8FB57E2DF7A9 , RUST_A8DCA2A455373209 , REFERENCE_A8DCA2A455373209 , RUST_D28D336923B93C59 , REFERENCE_D28D336923B93C59 , RUST_F1925266E775DF69 , REFERENCE_F1925266E775DF69 , RUST_C150069FDAF6D667 , REFERENCE_C150069FDAF6D667 , RUST_15915FD990368AF2 , REFERENCE_15915FD990368AF2 , RUST_25C2DD35B61ECA8B , REFERENCE_25C2DD35B61ECA8B , RUST_3492682DF98F1D6A , REFERENCE_3492682DF98F1D6A , RUST_6E12A97021698E92 , REFERENCE_6E12A97021698E92 , RUST_9D00DFB63FC747A2 , REFERENCE_9D00DFB63FC747A2 , RUST_AAB8199504953A4B , REFERENCE_AAB8199504953A4B , RUST_B913B256C35B6AE2 , REFERENCE_B913B256C35B6AE2 , RUST_D02E87FB0D5FC0C2 , REFERENCE_D02E87FB0D5FC0C2 , RUST_48E891447652675D , REFERENCE_48E891447652675D , RUST_9B650D0C0D43D4E6 , REFERENCE_9B650D0C0D43D4E6 , RUST_AC0DE736C9924A9D , REFERENCE_AC0DE736C9924A9D , RUST_E3E4541F0E2ECB8A , REFERENCE_E3E4541F0E2ECB8A , RUST_9981C7195F628499 , REFERENCE_9981C7195F628499 , RUST_DC70385DF5E6CAD8 , REFERENCE_DC70385DF5E6CAD8 , RUST_089A70AF4A375670 , REFERENCE_089A70AF4A375670 , RUST_0D963CA0549D46A6 , REFERENCE_0D963CA0549D46A6 , RUST_6C95A4D395A47829 , REFERENCE_6C95A4D395A47829 , RUST_827AE6811E99E364 , REFERENCE_827AE6811E99E364] , } , } ,);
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
