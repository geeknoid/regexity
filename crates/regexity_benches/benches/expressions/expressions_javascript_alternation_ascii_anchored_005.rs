//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_alternation_ascii_anchored_005";
regexity::regex!(
    Native0,
    "^(?:DoWhile|For|ForIn|ForOf|While)Statement$",
    dialect = JavaScript
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "^(?:DoWhile|For|ForIn|ForOf|While)Statement$",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "^(?:Call|Member|New|TaggedTemplate|Yield)Expression$",
    dialect = JavaScript
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "^(?:Call|Member|New|TaggedTemplate|Yield)Expression$",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "^(?:Program|BlockStatement|SwitchStatement|ForStatement|ForInStatement|ForOfStatement)$",
    dialect = JavaScript
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "^(?:Program|BlockStatement|SwitchStatement|ForStatement|ForInStatement|ForOfStatement)$",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "^(?:==|===|!=|!==|<|>|<=|>=)$",
    dialect = JavaScript
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^(?:==|===|!=|!==|<|>|<=|>=)$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "^(?:allowfullscreen|async|autofocus|autoplay|checked|controls|default|defer|disabled|disablepictureinpicture|disableremoteplayback|formnovalidate|inert|loop|muted|nomodule|novalidate|open|playsinline|readonly|required|reversed|scoped|seamless|selected|itemscope)$",
    dialect = JavaScript
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "^(?:allowfullscreen|async|autofocus|autoplay|checked|controls|default|defer|disabled|disablepictureinpicture|disableremoteplayback|formnovalidate|inert|loop|muted|nomodule|novalidate|open|playsinline|readonly|required|reversed|scoped|seamless|selected|itemscope)$",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "^(?:await|break|case|catch|class|const|continue|debugger|default|delete|do|else|enum|export|extends|false|finally|for|function|if|implements|import|in|instanceof|interface|let|new|null|package|private|protected|public|return|super|switch|static|this|throw|try|true|typeof|var|void|while|with|yield)$",
    dialect = JavaScript
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "^(?:await|break|case|catch|class|const|continue|debugger|default|delete|do|else|enum|export|extends|false|finally|for|function|if|implements|import|in|instanceof|interface|let|new|null|package|private|protected|public|return|super|switch|static|this|throw|try|true|typeof|var|void|while|with|yield)$",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "\\b(node-gyp|prebuild-install)\\b",
    dialect = JavaScript
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "\\b(node-gyp|prebuild-install)\\b", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "\\b(image|picture|photo)\\b", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "\\b(image|picture|photo)\\b", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "\\b(deprecated|must|required)\\b",
    dialect = JavaScript
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "\\b(deprecated|must|required)\\b", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "\\b(jsdoc|typo|spelling|documentation)\\b",
    dialect = JavaScript
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "\\b(jsdoc|typo|spelling|documentation)\\b",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "\\b(key|token|signature|sig|pwd)([(\\[.|])",
    dialect = JavaScript
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "\\b(key|token|signature|sig|pwd)([(\\[.|])",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "\\b(error|failed|unexpected|invalid|not found|not supported|not available|not possible|not implemented|doesn't support|conflict|conflicting|not existing|duplicate)\\b",
    dialect = JavaScript
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "\\b(error|failed|unexpected|invalid|not found|not supported|not available|not possible|not implemented|doesn't support|conflict|conflicting|not existing|duplicate)\\b",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "\\b(?:transform|all)(?:,|$)",
    dialect = JavaScript
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "\\b(?:transform|all)(?:,|$)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "\\b(?:image|picture|photo)\\b",
    dialect = JavaScript
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "\\b(?:image|picture|photo)\\b", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "\\b(?:AND|OR|WITH)\\b", dialect = JavaScript);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "\\b(?:AND|OR|WITH)\\b", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "(?:\\?|&)(worker|sharedworker)(?:&|$)",
    dialect = JavaScript
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "(?:\\?|&)(worker|sharedworker)(?:&|$)",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "(?:\\?|&)inline(?:$|&)", dialect = JavaScript);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "(?:\\?|&)inline(?:$|&)", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "(?:\\?|&)raw(?:&|$)", dialect = JavaScript);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "(?:\\?|&)raw(?:&|$)", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "[?&]vite-wasm-instance(?:&|$)",
    dialect = JavaScript
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "[?&]vite-wasm-instance(?:&|$)", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "(?:\\?|&)astro(?:&|=|$)", dialect = JavaScript);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "(?:\\?|&)astro(?:&|=|$)", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "(?:\\?|&)(?:url|raw|direct)(?:&|$)",
    dialect = JavaScript
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "(?:\\?|&)(?:url|raw|direct)(?:&|$)", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "[?&](?:worker|sharedworker|raw|url)\\b",
    dialect = JavaScript
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "[?&](?:worker|sharedworker|raw|url)\\b",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "(?:\\/index)?\\.(?:md|markdown|mdown|mkdn|mkd|mdwn|astro)$",
    dialect = JavaScript
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "(?:\\/index)?\\.(?:md|markdown|mdown|mkdn|mkd|mdwn|astro)$",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "\\.((c|m)?js)($|\\?)", dialect = JavaScript);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "\\.((c|m)?js)($|\\?)", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "\\.(css)($|\\?)", dialect = JavaScript);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "\\.(css)($|\\?)", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "\\.((c|m)?js|css)($|\\?)", dialect = JavaScript);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "\\.((c|m)?js|css)($|\\?)", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "\\.(m?ts|[jt]sx)$", dialect = JavaScript);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "\\.(m?ts|[jt]sx)$", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "\\.map($|\\?)", dialect = JavaScript);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "\\.map($|\\?)", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "\\.html(\\?|$)", dialect = JavaScript);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "\\.html(\\?|$)", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "\\.css(\\?|$)", dialect = JavaScript);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "\\.css(\\?|$)", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "\\.(astro|mdx)$", dialect = JavaScript);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "\\.(astro|mdx)$", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "\\.(cmd|ps1)$", dialect = JavaScript);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "\\.(cmd|ps1)$", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 9100usize,
        id: "836d012c67f3e2b0",
        pattern: "^(?:DoWhile|For|ForIn|ForOf|While)Statement$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/utils/ast-utils.js",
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
        index: 9094usize,
        id: "e9d0140e7a8f4c9e",
        pattern: "^(?:Call|Member|New|TaggedTemplate|Yield)Expression$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/no-unmodified-loop-condition.js",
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
        index: 9113usize,
        id: "47b6bd607aca87be",
        pattern: "^(?:Program|BlockStatement|SwitchStatement|ForStatement|ForInStatement|ForOfStatement)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/no-var.js",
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
        index: 9080usize,
        id: "d6679ff59f47f87f",
        pattern: "^(?:==|===|!=|!==|<|>|<=|>=)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/yoda.js",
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
        index: 9237usize,
        id: "07259cff99547d81",
        pattern: "^(?:allowfullscreen|async|autofocus|autoplay|checked|controls|default|defer|disabled|disablepictureinpicture|disableremoteplayback|formnovalidate|inert|loop|muted|nomodule|novalidate|open|playsinline|readonly|required|reversed|scoped|seamless|selected|itemscope)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/runtime/server/render/util.ts",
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
        index: 9244usize,
        id: "f411d10cf212e711",
        pattern: "^(?:await|break|case|catch|class|const|continue|debugger|default|delete|do|else|enum|export|extends|false|finally|for|function|if|implements|import|in|instanceof|interface|let|new|null|package|private|protected|public|return|super|switch|static|this|throw|try|true|typeof|var|void|while|with|yield)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/library/AssignLibraryPlugin.js",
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
        index: 7724usize,
        id: "3e7612a2124e54fa",
        pattern: "\\b(node-gyp|prebuild-install)\\b",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/plugin-npm/sources/NpmSemverResolver.ts",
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
        index: 7707usize,
        id: "8901b1921d2ac7a9",
        pattern: "\\b(image|picture|photo)\\b",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/phases/patterns.js",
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
        index: 7691usize,
        id: "9cc963eb345dfa83",
        pattern: "\\b(deprecated|must|required)\\b",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/stats/DefaultStatsPrinterPlugin.js",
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
        index: 7710usize,
        id: "c67f8bffb2a0a41f",
        pattern: "\\b(jsdoc|typo|spelling|documentation)\\b",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/utils/changelog.js",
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
        index: 7711usize,
        id: "3b814df55ecabf06",
        pattern: "\\b(key|token|signature|sig|pwd)([(\\[.|])",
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
        index: 7692usize,
        id: "8aaf57b97c7ad96a",
        pattern: "\\b(error|failed|unexpected|invalid|not found|not supported|not available|not possible|not implemented|doesn't support|conflict|conflicting|not existing|duplicate)\\b",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/stats/DefaultStatsPrinterPlugin.js",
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
        index: 7612usize,
        id: "c8ccd129020f7f08",
        pattern: "\\b(?:transform|all)(?:,|$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/packages/runtime-dom/src/components/Transition.ts",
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
        index: 7607usize,
        id: "18110016fa8022c4",
        pattern: "\\b(?:image|picture|photo)\\b",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/runtime/client/dev-toolbar/apps/audit/rules/a11y.ts",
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
        index: 7591usize,
        id: "4506fc902b3dd2cf",
        pattern: "\\b(?:AND|OR|WITH)\\b",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/deps/compliance/sbom/src/license.ts",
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
        index: 980usize,
        id: "e1eaf80da40e1a28",
        pattern: "(?:\\?|&)(worker|sharedworker)(?:&|$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/worker.ts",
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
        index: 982usize,
        id: "4dfc675540ae9f33",
        pattern: "(?:\\?|&)inline(?:$|&)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/content/vite-plugin-content-assets.ts",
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
        index: 984usize,
        id: "8c8aad8b979c77d6",
        pattern: "(?:\\?|&)raw(?:&|$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/vite-plugin-astro-server/util.ts",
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
        index: 5570usize,
        id: "ab947666962ad76b",
        pattern: "[?&]vite-wasm-instance(?:&|$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/wasm.ts",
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
        index: 981usize,
        id: "97fc04cd8c09c3b8",
        pattern: "(?:\\?|&)astro(?:&|=|$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/vite-plugin-astro/index.ts",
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
        index: 979usize,
        id: "0664fd88417501f4",
        pattern: "(?:\\?|&)(?:url|raw|direct)(?:&|$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/vite-plugin-utils/index.ts",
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
        index: 5554usize,
        id: "f08c472e001d04c4",
        pattern: "[?&](?:worker|sharedworker|raw|url)\\b",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-vite/src/index.ts",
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
        index: 965usize,
        id: "9a6c6ff31b9a51d9",
        pattern: "(?:\\/index)?\\.(?:md|markdown|mdown|mkdn|mkd|mdwn|astro)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/vite-plugin-utils/index.ts",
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
        index: 6592usize,
        id: "575d349d2d5de83f",
        pattern: "\\.((c|m)?js)($|\\?)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/WebpackOptionsApply.js",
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
        index: 6638usize,
        id: "b394006fa651e133",
        pattern: "\\.(css)($|\\?)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/WebpackOptionsApply.js",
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
        index: 6593usize,
        id: "02c40c5b910d1d8e",
        pattern: "\\.((c|m)?js|css)($|\\?)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/SourceMapDevToolPlugin.js",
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
        index: 6650usize,
        id: "40dea604a71dae6c",
        pattern: "\\.(m?ts|[jt]sx)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/esbuild.ts",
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
        index: 6747usize,
        id: "e9552c560a085c17",
        pattern: "\\.map($|\\?)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/server/middlewares/transform.ts",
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
        index: 6731usize,
        id: "2d2dc82627aa70fe",
        pattern: "\\.html(\\?|$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/html/HtmlModulesPlugin.js",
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
        index: 6720usize,
        id: "b9c07fafcd328fbe",
        pattern: "\\.css(\\?|$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/html/HtmlModulesPlugin.js",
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
        index: 6635usize,
        id: "645317998bb8127e",
        pattern: "\\.(astro|mdx)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/core/server-islands/vite-plugin-server-islands.ts",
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
        index: 6637usize,
        id: "fb082a31e87dfa82",
        pattern: "\\.(cmd|ps1)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/arborist/lib/arborist/reify.js",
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
    fn setup_rust_836d012c67f3e2b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_836D012C67F3E2B0,
        GROUP_NAME,
        "count_rust_dowhile_for_forin_forof_836d012c67f3e2b0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_836d012c67f3e2b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_836d012c67f3e2b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_836d012c67f3e2b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_836d012c67f3e2b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_836d012c67f3e2b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_836d012c67f3e2b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_836d012c67f3e2b0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_836d012c67f3e2b0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_836d012c67f3e2b0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_836d012c67f3e2b0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_836d012c67f3e2b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_836d012c67f3e2b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_836d012c67f3e2b0)]
    fn rust_836d012c67f3e2b0(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_836d012c67f3e2b0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_836d012c67f3e2b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_836D012C67F3E2B0,
        GROUP_NAME,
        "count_rust_dowhile_for_forin_forof_836d012c67f3e2b0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_836d012c67f3e2b0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_836d012c67f3e2b0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_836d012c67f3e2b0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_836d012c67f3e2b0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_836d012c67f3e2b0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_836d012c67f3e2b0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_836d012c67f3e2b0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_836d012c67f3e2b0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_836d012c67f3e2b0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_836d012c67f3e2b0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_836d012c67f3e2b0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_836d012c67f3e2b0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_836d012c67f3e2b0)]
    fn reference_836d012c67f3e2b0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_836d012c67f3e2b0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e9d0140e7a8f4c9e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E9D0140E7A8F4C9E,
        GROUP_NAME,
        "count_rust_call_member_new_taggedtempla_e9d0140e7a8f4c9e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e9d0140e7a8f4c9e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e9d0140e7a8f4c9e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e9d0140e7a8f4c9e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e9d0140e7a8f4c9e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e9d0140e7a8f4c9e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e9d0140e7a8f4c9e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e9d0140e7a8f4c9e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e9d0140e7a8f4c9e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e9d0140e7a8f4c9e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e9d0140e7a8f4c9e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e9d0140e7a8f4c9e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e9d0140e7a8f4c9e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e9d0140e7a8f4c9e)]
    fn rust_e9d0140e7a8f4c9e(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e9d0140e7a8f4c9e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e9d0140e7a8f4c9e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E9D0140E7A8F4C9E,
        GROUP_NAME,
        "count_rust_call_member_new_taggedtempla_e9d0140e7a8f4c9e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e9d0140e7a8f4c9e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e9d0140e7a8f4c9e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e9d0140e7a8f4c9e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e9d0140e7a8f4c9e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e9d0140e7a8f4c9e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e9d0140e7a8f4c9e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e9d0140e7a8f4c9e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e9d0140e7a8f4c9e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e9d0140e7a8f4c9e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e9d0140e7a8f4c9e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e9d0140e7a8f4c9e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e9d0140e7a8f4c9e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e9d0140e7a8f4c9e)]
    fn reference_e9d0140e7a8f4c9e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e9d0140e7a8f4c9e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_47b6bd607aca87be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_47B6BD607ACA87BE,
        GROUP_NAME,
        "count_rust_program_blockstatement_switc_47b6bd607aca87be"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_47b6bd607aca87be)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_47b6bd607aca87be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_47b6bd607aca87be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_47b6bd607aca87be)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_47b6bd607aca87be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_47b6bd607aca87be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_47b6bd607aca87be)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_47b6bd607aca87be)]
    #[bench::space_run(args = (8usize), setup = setup_rust_47b6bd607aca87be)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_47b6bd607aca87be)]
    #[bench::alternating(args = (10usize), setup = setup_rust_47b6bd607aca87be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_47b6bd607aca87be)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_47b6bd607aca87be)]
    fn rust_47b6bd607aca87be(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_47b6bd607aca87be"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_47b6bd607aca87be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_47B6BD607ACA87BE,
        GROUP_NAME,
        "count_rust_program_blockstatement_switc_47b6bd607aca87be"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_47b6bd607aca87be)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_47b6bd607aca87be)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_47b6bd607aca87be)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_47b6bd607aca87be)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_47b6bd607aca87be)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_47b6bd607aca87be)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_47b6bd607aca87be)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_47b6bd607aca87be)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_47b6bd607aca87be)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_47b6bd607aca87be)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_47b6bd607aca87be)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_47b6bd607aca87be)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_47b6bd607aca87be)]
    fn reference_47b6bd607aca87be(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_47b6bd607aca87be"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d6679ff59f47f87f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D6679FF59F47F87F,
        GROUP_NAME,
        "count_rust_pattern_d6679ff59f47f87f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d6679ff59f47f87f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d6679ff59f47f87f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d6679ff59f47f87f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d6679ff59f47f87f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d6679ff59f47f87f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d6679ff59f47f87f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d6679ff59f47f87f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d6679ff59f47f87f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d6679ff59f47f87f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d6679ff59f47f87f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d6679ff59f47f87f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d6679ff59f47f87f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d6679ff59f47f87f)]
    fn rust_d6679ff59f47f87f(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d6679ff59f47f87f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d6679ff59f47f87f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D6679FF59F47F87F,
        GROUP_NAME,
        "count_rust_pattern_d6679ff59f47f87f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d6679ff59f47f87f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d6679ff59f47f87f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d6679ff59f47f87f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d6679ff59f47f87f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d6679ff59f47f87f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d6679ff59f47f87f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d6679ff59f47f87f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d6679ff59f47f87f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d6679ff59f47f87f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d6679ff59f47f87f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d6679ff59f47f87f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d6679ff59f47f87f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d6679ff59f47f87f)]
    fn reference_d6679ff59f47f87f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d6679ff59f47f87f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_07259cff99547d81(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_07259CFF99547D81,
        GROUP_NAME,
        "count_rust_allowfullscreen_async_autofo_07259cff99547d81"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_07259cff99547d81)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_07259cff99547d81)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_07259cff99547d81)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_07259cff99547d81)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_07259cff99547d81)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_07259cff99547d81)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_07259cff99547d81)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_07259cff99547d81)]
    #[bench::space_run(args = (8usize), setup = setup_rust_07259cff99547d81)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_07259cff99547d81)]
    #[bench::alternating(args = (10usize), setup = setup_rust_07259cff99547d81)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_07259cff99547d81)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_07259cff99547d81)]
    fn rust_07259cff99547d81(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_07259cff99547d81"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_07259cff99547d81(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_07259CFF99547D81,
        GROUP_NAME,
        "count_rust_allowfullscreen_async_autofo_07259cff99547d81"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_07259cff99547d81)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_07259cff99547d81)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_07259cff99547d81)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_07259cff99547d81)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_07259cff99547d81)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_07259cff99547d81)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_07259cff99547d81)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_07259cff99547d81)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_07259cff99547d81)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_07259cff99547d81)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_07259cff99547d81)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_07259cff99547d81)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_07259cff99547d81)]
    fn reference_07259cff99547d81(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_07259cff99547d81"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f411d10cf212e711(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F411D10CF212E711,
        GROUP_NAME,
        "count_rust_await_break_case_catch_f411d10cf212e711"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f411d10cf212e711)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f411d10cf212e711)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f411d10cf212e711)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f411d10cf212e711)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f411d10cf212e711)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f411d10cf212e711)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f411d10cf212e711)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f411d10cf212e711)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f411d10cf212e711)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f411d10cf212e711)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f411d10cf212e711)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f411d10cf212e711)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f411d10cf212e711)]
    fn rust_f411d10cf212e711(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f411d10cf212e711"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f411d10cf212e711(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F411D10CF212E711,
        GROUP_NAME,
        "count_rust_await_break_case_catch_f411d10cf212e711"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f411d10cf212e711)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f411d10cf212e711)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f411d10cf212e711)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f411d10cf212e711)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f411d10cf212e711)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f411d10cf212e711)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f411d10cf212e711)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f411d10cf212e711)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f411d10cf212e711)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f411d10cf212e711)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f411d10cf212e711)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f411d10cf212e711)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f411d10cf212e711)]
    fn reference_f411d10cf212e711(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f411d10cf212e711"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3e7612a2124e54fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3E7612A2124E54FA,
        GROUP_NAME,
        "count_javascript_b_node_gyp_prebuild_3e7612a2124e54fa"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3e7612a2124e54fa)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3e7612a2124e54fa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3e7612a2124e54fa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3e7612a2124e54fa)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3e7612a2124e54fa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3e7612a2124e54fa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3e7612a2124e54fa)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3e7612a2124e54fa)]
    #[bench::space_run(args = (8usize), setup = setup_native_3e7612a2124e54fa)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3e7612a2124e54fa)]
    #[bench::alternating(args = (10usize), setup = setup_native_3e7612a2124e54fa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3e7612a2124e54fa)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3e7612a2124e54fa)]
    fn native_3e7612a2124e54fa(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3e7612a2124e54fa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3e7612a2124e54fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3E7612A2124E54FA,
        GROUP_NAME,
        "count_rust_b_node_gyp_prebuild_3e7612a2124e54fa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3e7612a2124e54fa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3e7612a2124e54fa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3e7612a2124e54fa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3e7612a2124e54fa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3e7612a2124e54fa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3e7612a2124e54fa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3e7612a2124e54fa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3e7612a2124e54fa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3e7612a2124e54fa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3e7612a2124e54fa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3e7612a2124e54fa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3e7612a2124e54fa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3e7612a2124e54fa)]
    fn rust_3e7612a2124e54fa(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3e7612a2124e54fa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3e7612a2124e54fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3E7612A2124E54FA,
        GROUP_NAME,
        "count_rust_b_node_gyp_prebuild_3e7612a2124e54fa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3e7612a2124e54fa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3e7612a2124e54fa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3e7612a2124e54fa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3e7612a2124e54fa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3e7612a2124e54fa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3e7612a2124e54fa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3e7612a2124e54fa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3e7612a2124e54fa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3e7612a2124e54fa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3e7612a2124e54fa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3e7612a2124e54fa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3e7612a2124e54fa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3e7612a2124e54fa)]
    fn reference_3e7612a2124e54fa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3e7612a2124e54fa"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8901b1921d2ac7a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8901B1921D2AC7A9,
        GROUP_NAME,
        "count_javascript_b_image_picture_photo_8901b1921d2ac7a9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8901b1921d2ac7a9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8901b1921d2ac7a9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8901b1921d2ac7a9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8901b1921d2ac7a9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8901b1921d2ac7a9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8901b1921d2ac7a9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8901b1921d2ac7a9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8901b1921d2ac7a9)]
    #[bench::space_run(args = (8usize), setup = setup_native_8901b1921d2ac7a9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8901b1921d2ac7a9)]
    #[bench::alternating(args = (10usize), setup = setup_native_8901b1921d2ac7a9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8901b1921d2ac7a9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8901b1921d2ac7a9)]
    fn native_8901b1921d2ac7a9(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8901b1921d2ac7a9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8901b1921d2ac7a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8901B1921D2AC7A9,
        GROUP_NAME,
        "count_rust_b_image_picture_photo_8901b1921d2ac7a9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8901b1921d2ac7a9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8901b1921d2ac7a9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8901b1921d2ac7a9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8901b1921d2ac7a9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8901b1921d2ac7a9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8901b1921d2ac7a9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8901b1921d2ac7a9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8901b1921d2ac7a9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8901b1921d2ac7a9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8901b1921d2ac7a9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8901b1921d2ac7a9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8901b1921d2ac7a9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8901b1921d2ac7a9)]
    fn rust_8901b1921d2ac7a9(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8901b1921d2ac7a9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8901b1921d2ac7a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8901B1921D2AC7A9,
        GROUP_NAME,
        "count_rust_b_image_picture_photo_8901b1921d2ac7a9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8901b1921d2ac7a9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8901b1921d2ac7a9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8901b1921d2ac7a9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8901b1921d2ac7a9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8901b1921d2ac7a9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8901b1921d2ac7a9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8901b1921d2ac7a9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8901b1921d2ac7a9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8901b1921d2ac7a9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8901b1921d2ac7a9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8901b1921d2ac7a9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8901b1921d2ac7a9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8901b1921d2ac7a9)]
    fn reference_8901b1921d2ac7a9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8901b1921d2ac7a9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9cc963eb345dfa83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9CC963EB345DFA83,
        GROUP_NAME,
        "count_javascript_b_deprecated_must_required_9cc963eb345dfa83"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9cc963eb345dfa83)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9cc963eb345dfa83)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9cc963eb345dfa83)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9cc963eb345dfa83)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9cc963eb345dfa83)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9cc963eb345dfa83)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9cc963eb345dfa83)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9cc963eb345dfa83)]
    #[bench::space_run(args = (8usize), setup = setup_native_9cc963eb345dfa83)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9cc963eb345dfa83)]
    #[bench::alternating(args = (10usize), setup = setup_native_9cc963eb345dfa83)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9cc963eb345dfa83)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9cc963eb345dfa83)]
    fn native_9cc963eb345dfa83(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9cc963eb345dfa83"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9cc963eb345dfa83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9CC963EB345DFA83,
        GROUP_NAME,
        "count_rust_b_deprecated_must_required_9cc963eb345dfa83"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9cc963eb345dfa83)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9cc963eb345dfa83)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9cc963eb345dfa83)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9cc963eb345dfa83)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9cc963eb345dfa83)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9cc963eb345dfa83)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9cc963eb345dfa83)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9cc963eb345dfa83)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9cc963eb345dfa83)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9cc963eb345dfa83)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9cc963eb345dfa83)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9cc963eb345dfa83)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9cc963eb345dfa83)]
    fn rust_9cc963eb345dfa83(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9cc963eb345dfa83"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9cc963eb345dfa83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9CC963EB345DFA83,
        GROUP_NAME,
        "count_rust_b_deprecated_must_required_9cc963eb345dfa83"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9cc963eb345dfa83)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9cc963eb345dfa83)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9cc963eb345dfa83)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9cc963eb345dfa83)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9cc963eb345dfa83)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9cc963eb345dfa83)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9cc963eb345dfa83)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9cc963eb345dfa83)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9cc963eb345dfa83)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9cc963eb345dfa83)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9cc963eb345dfa83)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9cc963eb345dfa83)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9cc963eb345dfa83)]
    fn reference_9cc963eb345dfa83(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9cc963eb345dfa83"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c67f8bffb2a0a41f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C67F8BFFB2A0A41F,
        GROUP_NAME,
        "count_javascript_b_jsdoc_typo_spelling_c67f8bffb2a0a41f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c67f8bffb2a0a41f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c67f8bffb2a0a41f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c67f8bffb2a0a41f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c67f8bffb2a0a41f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c67f8bffb2a0a41f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c67f8bffb2a0a41f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c67f8bffb2a0a41f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c67f8bffb2a0a41f)]
    #[bench::space_run(args = (8usize), setup = setup_native_c67f8bffb2a0a41f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c67f8bffb2a0a41f)]
    #[bench::alternating(args = (10usize), setup = setup_native_c67f8bffb2a0a41f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c67f8bffb2a0a41f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c67f8bffb2a0a41f)]
    fn native_c67f8bffb2a0a41f(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c67f8bffb2a0a41f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c67f8bffb2a0a41f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C67F8BFFB2A0A41F,
        GROUP_NAME,
        "count_rust_b_jsdoc_typo_spelling_c67f8bffb2a0a41f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c67f8bffb2a0a41f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c67f8bffb2a0a41f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c67f8bffb2a0a41f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c67f8bffb2a0a41f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c67f8bffb2a0a41f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c67f8bffb2a0a41f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c67f8bffb2a0a41f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c67f8bffb2a0a41f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c67f8bffb2a0a41f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c67f8bffb2a0a41f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c67f8bffb2a0a41f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c67f8bffb2a0a41f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c67f8bffb2a0a41f)]
    fn rust_c67f8bffb2a0a41f(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c67f8bffb2a0a41f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c67f8bffb2a0a41f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C67F8BFFB2A0A41F,
        GROUP_NAME,
        "count_rust_b_jsdoc_typo_spelling_c67f8bffb2a0a41f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c67f8bffb2a0a41f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c67f8bffb2a0a41f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c67f8bffb2a0a41f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c67f8bffb2a0a41f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c67f8bffb2a0a41f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c67f8bffb2a0a41f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c67f8bffb2a0a41f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c67f8bffb2a0a41f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c67f8bffb2a0a41f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c67f8bffb2a0a41f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c67f8bffb2a0a41f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c67f8bffb2a0a41f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c67f8bffb2a0a41f)]
    fn reference_c67f8bffb2a0a41f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c67f8bffb2a0a41f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3b814df55ecabf06(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3B814DF55ECABF06,
        GROUP_NAME,
        "count_javascript_b_key_token_signature_3b814df55ecabf06"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3b814df55ecabf06)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3b814df55ecabf06)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3b814df55ecabf06)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3b814df55ecabf06)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3b814df55ecabf06)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3b814df55ecabf06)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3b814df55ecabf06)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3b814df55ecabf06)]
    #[bench::space_run(args = (8usize), setup = setup_native_3b814df55ecabf06)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3b814df55ecabf06)]
    #[bench::alternating(args = (10usize), setup = setup_native_3b814df55ecabf06)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3b814df55ecabf06)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3b814df55ecabf06)]
    fn native_3b814df55ecabf06(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3b814df55ecabf06"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3b814df55ecabf06(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3B814DF55ECABF06,
        GROUP_NAME,
        "count_rust_b_key_token_signature_3b814df55ecabf06"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3b814df55ecabf06)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3b814df55ecabf06)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3b814df55ecabf06)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3b814df55ecabf06)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3b814df55ecabf06)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3b814df55ecabf06)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3b814df55ecabf06)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3b814df55ecabf06)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3b814df55ecabf06)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3b814df55ecabf06)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3b814df55ecabf06)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3b814df55ecabf06)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3b814df55ecabf06)]
    fn rust_3b814df55ecabf06(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3b814df55ecabf06"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3b814df55ecabf06(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3B814DF55ECABF06,
        GROUP_NAME,
        "count_rust_b_key_token_signature_3b814df55ecabf06"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3b814df55ecabf06)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3b814df55ecabf06)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3b814df55ecabf06)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3b814df55ecabf06)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3b814df55ecabf06)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3b814df55ecabf06)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3b814df55ecabf06)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3b814df55ecabf06)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3b814df55ecabf06)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3b814df55ecabf06)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3b814df55ecabf06)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3b814df55ecabf06)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3b814df55ecabf06)]
    fn reference_3b814df55ecabf06(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3b814df55ecabf06"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8aaf57b97c7ad96a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8AAF57B97C7AD96A,
        GROUP_NAME,
        "count_javascript_b_error_failed_unexpected_8aaf57b97c7ad96a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8aaf57b97c7ad96a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8aaf57b97c7ad96a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8aaf57b97c7ad96a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8aaf57b97c7ad96a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8aaf57b97c7ad96a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8aaf57b97c7ad96a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8aaf57b97c7ad96a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8aaf57b97c7ad96a)]
    #[bench::space_run(args = (8usize), setup = setup_native_8aaf57b97c7ad96a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8aaf57b97c7ad96a)]
    #[bench::alternating(args = (10usize), setup = setup_native_8aaf57b97c7ad96a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8aaf57b97c7ad96a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8aaf57b97c7ad96a)]
    fn native_8aaf57b97c7ad96a(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8aaf57b97c7ad96a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8aaf57b97c7ad96a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8AAF57B97C7AD96A,
        GROUP_NAME,
        "count_rust_b_error_failed_unexpected_8aaf57b97c7ad96a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8aaf57b97c7ad96a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8aaf57b97c7ad96a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8aaf57b97c7ad96a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8aaf57b97c7ad96a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8aaf57b97c7ad96a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8aaf57b97c7ad96a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8aaf57b97c7ad96a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8aaf57b97c7ad96a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8aaf57b97c7ad96a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8aaf57b97c7ad96a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8aaf57b97c7ad96a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8aaf57b97c7ad96a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8aaf57b97c7ad96a)]
    fn rust_8aaf57b97c7ad96a(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8aaf57b97c7ad96a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8aaf57b97c7ad96a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8AAF57B97C7AD96A,
        GROUP_NAME,
        "count_rust_b_error_failed_unexpected_8aaf57b97c7ad96a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8aaf57b97c7ad96a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8aaf57b97c7ad96a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8aaf57b97c7ad96a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8aaf57b97c7ad96a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8aaf57b97c7ad96a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8aaf57b97c7ad96a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8aaf57b97c7ad96a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8aaf57b97c7ad96a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8aaf57b97c7ad96a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8aaf57b97c7ad96a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8aaf57b97c7ad96a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8aaf57b97c7ad96a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8aaf57b97c7ad96a)]
    fn reference_8aaf57b97c7ad96a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8aaf57b97c7ad96a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c8ccd129020f7f08(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C8CCD129020F7F08,
        GROUP_NAME,
        "count_javascript_b_transform_all_c8ccd129020f7f08"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c8ccd129020f7f08)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c8ccd129020f7f08)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c8ccd129020f7f08)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c8ccd129020f7f08)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c8ccd129020f7f08)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c8ccd129020f7f08)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c8ccd129020f7f08)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c8ccd129020f7f08)]
    #[bench::space_run(args = (8usize), setup = setup_native_c8ccd129020f7f08)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c8ccd129020f7f08)]
    #[bench::alternating(args = (10usize), setup = setup_native_c8ccd129020f7f08)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c8ccd129020f7f08)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c8ccd129020f7f08)]
    fn native_c8ccd129020f7f08(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c8ccd129020f7f08"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c8ccd129020f7f08(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C8CCD129020F7F08,
        GROUP_NAME,
        "count_rust_b_transform_all_c8ccd129020f7f08"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c8ccd129020f7f08)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c8ccd129020f7f08)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c8ccd129020f7f08)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c8ccd129020f7f08)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c8ccd129020f7f08)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c8ccd129020f7f08)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c8ccd129020f7f08)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c8ccd129020f7f08)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c8ccd129020f7f08)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c8ccd129020f7f08)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c8ccd129020f7f08)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c8ccd129020f7f08)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c8ccd129020f7f08)]
    fn rust_c8ccd129020f7f08(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c8ccd129020f7f08"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c8ccd129020f7f08(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C8CCD129020F7F08,
        GROUP_NAME,
        "count_rust_b_transform_all_c8ccd129020f7f08"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c8ccd129020f7f08)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c8ccd129020f7f08)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c8ccd129020f7f08)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c8ccd129020f7f08)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c8ccd129020f7f08)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c8ccd129020f7f08)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c8ccd129020f7f08)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c8ccd129020f7f08)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c8ccd129020f7f08)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c8ccd129020f7f08)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c8ccd129020f7f08)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c8ccd129020f7f08)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c8ccd129020f7f08)]
    fn reference_c8ccd129020f7f08(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c8ccd129020f7f08"
        );
        std::hint::black_box(result)
    }
    fn setup_native_18110016fa8022c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_18110016FA8022C4,
        GROUP_NAME,
        "count_javascript_b_image_picture_photo_18110016fa8022c4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_18110016fa8022c4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_18110016fa8022c4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_18110016fa8022c4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_18110016fa8022c4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_18110016fa8022c4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_18110016fa8022c4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_18110016fa8022c4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_18110016fa8022c4)]
    #[bench::space_run(args = (8usize), setup = setup_native_18110016fa8022c4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_18110016fa8022c4)]
    #[bench::alternating(args = (10usize), setup = setup_native_18110016fa8022c4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_18110016fa8022c4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_18110016fa8022c4)]
    fn native_18110016fa8022c4(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_18110016fa8022c4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_18110016fa8022c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_18110016FA8022C4,
        GROUP_NAME,
        "count_rust_b_image_picture_photo_18110016fa8022c4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_18110016fa8022c4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_18110016fa8022c4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_18110016fa8022c4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_18110016fa8022c4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_18110016fa8022c4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_18110016fa8022c4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_18110016fa8022c4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_18110016fa8022c4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_18110016fa8022c4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_18110016fa8022c4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_18110016fa8022c4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_18110016fa8022c4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_18110016fa8022c4)]
    fn rust_18110016fa8022c4(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_18110016fa8022c4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_18110016fa8022c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_18110016FA8022C4,
        GROUP_NAME,
        "count_rust_b_image_picture_photo_18110016fa8022c4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_18110016fa8022c4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_18110016fa8022c4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_18110016fa8022c4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_18110016fa8022c4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_18110016fa8022c4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_18110016fa8022c4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_18110016fa8022c4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_18110016fa8022c4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_18110016fa8022c4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_18110016fa8022c4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_18110016fa8022c4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_18110016fa8022c4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_18110016fa8022c4)]
    fn reference_18110016fa8022c4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_18110016fa8022c4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4506fc902b3dd2cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4506FC902B3DD2CF,
        GROUP_NAME,
        "count_javascript_b_and_or_with_4506fc902b3dd2cf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4506fc902b3dd2cf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4506fc902b3dd2cf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4506fc902b3dd2cf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4506fc902b3dd2cf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4506fc902b3dd2cf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4506fc902b3dd2cf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4506fc902b3dd2cf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4506fc902b3dd2cf)]
    #[bench::space_run(args = (8usize), setup = setup_native_4506fc902b3dd2cf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4506fc902b3dd2cf)]
    #[bench::alternating(args = (10usize), setup = setup_native_4506fc902b3dd2cf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4506fc902b3dd2cf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4506fc902b3dd2cf)]
    fn native_4506fc902b3dd2cf(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4506fc902b3dd2cf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4506fc902b3dd2cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4506FC902B3DD2CF,
        GROUP_NAME,
        "count_rust_b_and_or_with_4506fc902b3dd2cf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4506fc902b3dd2cf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4506fc902b3dd2cf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4506fc902b3dd2cf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4506fc902b3dd2cf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4506fc902b3dd2cf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4506fc902b3dd2cf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4506fc902b3dd2cf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4506fc902b3dd2cf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4506fc902b3dd2cf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4506fc902b3dd2cf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4506fc902b3dd2cf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4506fc902b3dd2cf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4506fc902b3dd2cf)]
    fn rust_4506fc902b3dd2cf(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4506fc902b3dd2cf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4506fc902b3dd2cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4506FC902B3DD2CF,
        GROUP_NAME,
        "count_rust_b_and_or_with_4506fc902b3dd2cf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4506fc902b3dd2cf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4506fc902b3dd2cf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4506fc902b3dd2cf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4506fc902b3dd2cf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4506fc902b3dd2cf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4506fc902b3dd2cf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4506fc902b3dd2cf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4506fc902b3dd2cf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4506fc902b3dd2cf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4506fc902b3dd2cf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4506fc902b3dd2cf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4506fc902b3dd2cf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4506fc902b3dd2cf)]
    fn reference_4506fc902b3dd2cf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4506fc902b3dd2cf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e1eaf80da40e1a28(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E1EAF80DA40E1A28,
        GROUP_NAME,
        "count_rust_worker_sharedworker_e1eaf80da40e1a28"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e1eaf80da40e1a28)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e1eaf80da40e1a28)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e1eaf80da40e1a28)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e1eaf80da40e1a28)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e1eaf80da40e1a28)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e1eaf80da40e1a28)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e1eaf80da40e1a28)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e1eaf80da40e1a28)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e1eaf80da40e1a28)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e1eaf80da40e1a28)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e1eaf80da40e1a28)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e1eaf80da40e1a28)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e1eaf80da40e1a28)]
    fn rust_e1eaf80da40e1a28(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e1eaf80da40e1a28"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e1eaf80da40e1a28(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E1EAF80DA40E1A28,
        GROUP_NAME,
        "count_rust_worker_sharedworker_e1eaf80da40e1a28"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e1eaf80da40e1a28)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e1eaf80da40e1a28)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e1eaf80da40e1a28)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e1eaf80da40e1a28)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e1eaf80da40e1a28)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e1eaf80da40e1a28)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e1eaf80da40e1a28)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e1eaf80da40e1a28)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e1eaf80da40e1a28)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e1eaf80da40e1a28)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e1eaf80da40e1a28)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e1eaf80da40e1a28)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e1eaf80da40e1a28)]
    fn reference_e1eaf80da40e1a28(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e1eaf80da40e1a28"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4dfc675540ae9f33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4DFC675540AE9F33,
        GROUP_NAME,
        "count_rust_inline_4dfc675540ae9f33"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4dfc675540ae9f33)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4dfc675540ae9f33)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4dfc675540ae9f33)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4dfc675540ae9f33)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4dfc675540ae9f33)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4dfc675540ae9f33)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4dfc675540ae9f33)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4dfc675540ae9f33)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4dfc675540ae9f33)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4dfc675540ae9f33)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4dfc675540ae9f33)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4dfc675540ae9f33)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4dfc675540ae9f33)]
    fn rust_4dfc675540ae9f33(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4dfc675540ae9f33"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4dfc675540ae9f33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4DFC675540AE9F33,
        GROUP_NAME,
        "count_rust_inline_4dfc675540ae9f33"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4dfc675540ae9f33)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4dfc675540ae9f33)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4dfc675540ae9f33)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4dfc675540ae9f33)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4dfc675540ae9f33)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4dfc675540ae9f33)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4dfc675540ae9f33)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4dfc675540ae9f33)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4dfc675540ae9f33)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4dfc675540ae9f33)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4dfc675540ae9f33)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4dfc675540ae9f33)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4dfc675540ae9f33)]
    fn reference_4dfc675540ae9f33(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4dfc675540ae9f33"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8c8aad8b979c77d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8C8AAD8B979C77D6, GROUP_NAME, "count_rust_raw_8c8aad8b979c77d6")]
    #[bench::empty(args = (0usize), setup = setup_rust_8c8aad8b979c77d6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8c8aad8b979c77d6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8c8aad8b979c77d6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8c8aad8b979c77d6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8c8aad8b979c77d6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8c8aad8b979c77d6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8c8aad8b979c77d6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8c8aad8b979c77d6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8c8aad8b979c77d6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8c8aad8b979c77d6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8c8aad8b979c77d6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8c8aad8b979c77d6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8c8aad8b979c77d6)]
    fn rust_8c8aad8b979c77d6(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8c8aad8b979c77d6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8c8aad8b979c77d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8C8AAD8B979C77D6,
        GROUP_NAME,
        "count_rust_raw_8c8aad8b979c77d6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8c8aad8b979c77d6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8c8aad8b979c77d6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8c8aad8b979c77d6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8c8aad8b979c77d6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8c8aad8b979c77d6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8c8aad8b979c77d6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8c8aad8b979c77d6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8c8aad8b979c77d6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8c8aad8b979c77d6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8c8aad8b979c77d6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8c8aad8b979c77d6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8c8aad8b979c77d6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8c8aad8b979c77d6)]
    fn reference_8c8aad8b979c77d6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8c8aad8b979c77d6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ab947666962ad76b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AB947666962AD76B,
        GROUP_NAME,
        "count_rust_vite_wasm_instance_ab947666962ad76b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ab947666962ad76b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ab947666962ad76b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ab947666962ad76b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ab947666962ad76b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ab947666962ad76b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ab947666962ad76b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ab947666962ad76b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ab947666962ad76b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ab947666962ad76b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ab947666962ad76b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ab947666962ad76b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ab947666962ad76b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ab947666962ad76b)]
    fn rust_ab947666962ad76b(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ab947666962ad76b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ab947666962ad76b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AB947666962AD76B,
        GROUP_NAME,
        "count_rust_vite_wasm_instance_ab947666962ad76b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ab947666962ad76b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ab947666962ad76b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ab947666962ad76b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ab947666962ad76b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ab947666962ad76b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ab947666962ad76b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ab947666962ad76b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ab947666962ad76b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ab947666962ad76b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ab947666962ad76b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ab947666962ad76b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ab947666962ad76b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ab947666962ad76b)]
    fn reference_ab947666962ad76b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ab947666962ad76b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_97fc04cd8c09c3b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_97FC04CD8C09C3B8, GROUP_NAME, "count_rust_astro_97fc04cd8c09c3b8")]
    #[bench::empty(args = (0usize), setup = setup_rust_97fc04cd8c09c3b8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_97fc04cd8c09c3b8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_97fc04cd8c09c3b8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_97fc04cd8c09c3b8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_97fc04cd8c09c3b8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_97fc04cd8c09c3b8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_97fc04cd8c09c3b8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_97fc04cd8c09c3b8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_97fc04cd8c09c3b8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_97fc04cd8c09c3b8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_97fc04cd8c09c3b8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_97fc04cd8c09c3b8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_97fc04cd8c09c3b8)]
    fn rust_97fc04cd8c09c3b8(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_97fc04cd8c09c3b8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_97fc04cd8c09c3b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_97FC04CD8C09C3B8,
        GROUP_NAME,
        "count_rust_astro_97fc04cd8c09c3b8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_97fc04cd8c09c3b8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_97fc04cd8c09c3b8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_97fc04cd8c09c3b8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_97fc04cd8c09c3b8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_97fc04cd8c09c3b8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_97fc04cd8c09c3b8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_97fc04cd8c09c3b8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_97fc04cd8c09c3b8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_97fc04cd8c09c3b8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_97fc04cd8c09c3b8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_97fc04cd8c09c3b8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_97fc04cd8c09c3b8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_97fc04cd8c09c3b8)]
    fn reference_97fc04cd8c09c3b8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_97fc04cd8c09c3b8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0664fd88417501f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0664FD88417501F4,
        GROUP_NAME,
        "count_rust_url_raw_direct_0664fd88417501f4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0664fd88417501f4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0664fd88417501f4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0664fd88417501f4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0664fd88417501f4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0664fd88417501f4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0664fd88417501f4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0664fd88417501f4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0664fd88417501f4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0664fd88417501f4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0664fd88417501f4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0664fd88417501f4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0664fd88417501f4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0664fd88417501f4)]
    fn rust_0664fd88417501f4(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0664fd88417501f4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0664fd88417501f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0664FD88417501F4,
        GROUP_NAME,
        "count_rust_url_raw_direct_0664fd88417501f4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0664fd88417501f4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0664fd88417501f4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0664fd88417501f4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0664fd88417501f4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0664fd88417501f4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0664fd88417501f4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0664fd88417501f4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0664fd88417501f4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0664fd88417501f4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0664fd88417501f4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0664fd88417501f4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0664fd88417501f4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0664fd88417501f4)]
    fn reference_0664fd88417501f4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0664fd88417501f4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f08c472e001d04c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F08C472E001D04C4,
        GROUP_NAME,
        "count_javascript_worker_sharedworker_raw_url_f08c472e001d04c4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f08c472e001d04c4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f08c472e001d04c4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f08c472e001d04c4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f08c472e001d04c4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f08c472e001d04c4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f08c472e001d04c4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f08c472e001d04c4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f08c472e001d04c4)]
    #[bench::space_run(args = (8usize), setup = setup_native_f08c472e001d04c4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f08c472e001d04c4)]
    #[bench::alternating(args = (10usize), setup = setup_native_f08c472e001d04c4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f08c472e001d04c4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f08c472e001d04c4)]
    fn native_f08c472e001d04c4(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f08c472e001d04c4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f08c472e001d04c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F08C472E001D04C4,
        GROUP_NAME,
        "count_rust_worker_sharedworker_raw_url_f08c472e001d04c4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f08c472e001d04c4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f08c472e001d04c4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f08c472e001d04c4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f08c472e001d04c4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f08c472e001d04c4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f08c472e001d04c4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f08c472e001d04c4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f08c472e001d04c4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f08c472e001d04c4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f08c472e001d04c4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f08c472e001d04c4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f08c472e001d04c4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f08c472e001d04c4)]
    fn rust_f08c472e001d04c4(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f08c472e001d04c4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f08c472e001d04c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F08C472E001D04C4,
        GROUP_NAME,
        "count_rust_worker_sharedworker_raw_url_f08c472e001d04c4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f08c472e001d04c4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f08c472e001d04c4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f08c472e001d04c4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f08c472e001d04c4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f08c472e001d04c4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f08c472e001d04c4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f08c472e001d04c4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f08c472e001d04c4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f08c472e001d04c4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f08c472e001d04c4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f08c472e001d04c4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f08c472e001d04c4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f08c472e001d04c4)]
    fn reference_f08c472e001d04c4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f08c472e001d04c4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9a6c6ff31b9a51d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9A6C6FF31B9A51D9,
        GROUP_NAME,
        "count_rust_index_md_markdown_mdown_9a6c6ff31b9a51d9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9a6c6ff31b9a51d9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9a6c6ff31b9a51d9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9a6c6ff31b9a51d9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9a6c6ff31b9a51d9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9a6c6ff31b9a51d9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9a6c6ff31b9a51d9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9a6c6ff31b9a51d9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9a6c6ff31b9a51d9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9a6c6ff31b9a51d9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9a6c6ff31b9a51d9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9a6c6ff31b9a51d9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9a6c6ff31b9a51d9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9a6c6ff31b9a51d9)]
    fn rust_9a6c6ff31b9a51d9(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9a6c6ff31b9a51d9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9a6c6ff31b9a51d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9A6C6FF31B9A51D9,
        GROUP_NAME,
        "count_rust_index_md_markdown_mdown_9a6c6ff31b9a51d9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9a6c6ff31b9a51d9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9a6c6ff31b9a51d9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9a6c6ff31b9a51d9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9a6c6ff31b9a51d9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9a6c6ff31b9a51d9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9a6c6ff31b9a51d9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9a6c6ff31b9a51d9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9a6c6ff31b9a51d9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9a6c6ff31b9a51d9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9a6c6ff31b9a51d9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9a6c6ff31b9a51d9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9a6c6ff31b9a51d9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9a6c6ff31b9a51d9)]
    fn reference_9a6c6ff31b9a51d9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9a6c6ff31b9a51d9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_575d349d2d5de83f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_575D349D2D5DE83F,
        GROUP_NAME,
        "count_rust_c_m_js_575d349d2d5de83f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_575d349d2d5de83f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_575d349d2d5de83f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_575d349d2d5de83f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_575d349d2d5de83f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_575d349d2d5de83f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_575d349d2d5de83f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_575d349d2d5de83f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_575d349d2d5de83f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_575d349d2d5de83f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_575d349d2d5de83f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_575d349d2d5de83f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_575d349d2d5de83f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_575d349d2d5de83f)]
    fn rust_575d349d2d5de83f(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_575d349d2d5de83f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_575d349d2d5de83f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_575D349D2D5DE83F,
        GROUP_NAME,
        "count_rust_c_m_js_575d349d2d5de83f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_575d349d2d5de83f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_575d349d2d5de83f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_575d349d2d5de83f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_575d349d2d5de83f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_575d349d2d5de83f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_575d349d2d5de83f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_575d349d2d5de83f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_575d349d2d5de83f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_575d349d2d5de83f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_575d349d2d5de83f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_575d349d2d5de83f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_575d349d2d5de83f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_575d349d2d5de83f)]
    fn reference_575d349d2d5de83f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_575d349d2d5de83f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b394006fa651e133(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B394006FA651E133, GROUP_NAME, "count_rust_css_b394006fa651e133")]
    #[bench::empty(args = (0usize), setup = setup_rust_b394006fa651e133)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b394006fa651e133)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b394006fa651e133)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b394006fa651e133)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b394006fa651e133)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b394006fa651e133)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b394006fa651e133)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b394006fa651e133)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b394006fa651e133)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b394006fa651e133)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b394006fa651e133)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b394006fa651e133)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b394006fa651e133)]
    fn rust_b394006fa651e133(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b394006fa651e133"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b394006fa651e133(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B394006FA651E133,
        GROUP_NAME,
        "count_rust_css_b394006fa651e133"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b394006fa651e133)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b394006fa651e133)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b394006fa651e133)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b394006fa651e133)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b394006fa651e133)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b394006fa651e133)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b394006fa651e133)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b394006fa651e133)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b394006fa651e133)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b394006fa651e133)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b394006fa651e133)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b394006fa651e133)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b394006fa651e133)]
    fn reference_b394006fa651e133(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b394006fa651e133"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_02c40c5b910d1d8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_02C40C5B910D1D8E,
        GROUP_NAME,
        "count_rust_c_m_js_css_02c40c5b910d1d8e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_02c40c5b910d1d8e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_02c40c5b910d1d8e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_02c40c5b910d1d8e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_02c40c5b910d1d8e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_02c40c5b910d1d8e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_02c40c5b910d1d8e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_02c40c5b910d1d8e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_02c40c5b910d1d8e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_02c40c5b910d1d8e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_02c40c5b910d1d8e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_02c40c5b910d1d8e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_02c40c5b910d1d8e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_02c40c5b910d1d8e)]
    fn rust_02c40c5b910d1d8e(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_02c40c5b910d1d8e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_02c40c5b910d1d8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_02C40C5B910D1D8E,
        GROUP_NAME,
        "count_rust_c_m_js_css_02c40c5b910d1d8e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_02c40c5b910d1d8e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_02c40c5b910d1d8e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_02c40c5b910d1d8e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_02c40c5b910d1d8e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_02c40c5b910d1d8e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_02c40c5b910d1d8e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_02c40c5b910d1d8e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_02c40c5b910d1d8e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_02c40c5b910d1d8e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_02c40c5b910d1d8e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_02c40c5b910d1d8e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_02c40c5b910d1d8e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_02c40c5b910d1d8e)]
    fn reference_02c40c5b910d1d8e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_02c40c5b910d1d8e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_40dea604a71dae6c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_40DEA604A71DAE6C,
        GROUP_NAME,
        "count_rust_m_ts_jt_sx_40dea604a71dae6c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_40dea604a71dae6c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_40dea604a71dae6c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_40dea604a71dae6c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_40dea604a71dae6c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_40dea604a71dae6c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_40dea604a71dae6c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_40dea604a71dae6c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_40dea604a71dae6c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_40dea604a71dae6c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_40dea604a71dae6c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_40dea604a71dae6c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_40dea604a71dae6c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_40dea604a71dae6c)]
    fn rust_40dea604a71dae6c(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_40dea604a71dae6c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_40dea604a71dae6c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_40DEA604A71DAE6C,
        GROUP_NAME,
        "count_rust_m_ts_jt_sx_40dea604a71dae6c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_40dea604a71dae6c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_40dea604a71dae6c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_40dea604a71dae6c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_40dea604a71dae6c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_40dea604a71dae6c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_40dea604a71dae6c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_40dea604a71dae6c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_40dea604a71dae6c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_40dea604a71dae6c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_40dea604a71dae6c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_40dea604a71dae6c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_40dea604a71dae6c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_40dea604a71dae6c)]
    fn reference_40dea604a71dae6c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_40dea604a71dae6c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e9552c560a085c17(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E9552C560A085C17, GROUP_NAME, "count_rust_map_e9552c560a085c17")]
    #[bench::empty(args = (0usize), setup = setup_rust_e9552c560a085c17)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e9552c560a085c17)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e9552c560a085c17)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e9552c560a085c17)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e9552c560a085c17)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e9552c560a085c17)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e9552c560a085c17)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e9552c560a085c17)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e9552c560a085c17)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e9552c560a085c17)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e9552c560a085c17)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e9552c560a085c17)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e9552c560a085c17)]
    fn rust_e9552c560a085c17(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e9552c560a085c17"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e9552c560a085c17(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E9552C560A085C17,
        GROUP_NAME,
        "count_rust_map_e9552c560a085c17"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e9552c560a085c17)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e9552c560a085c17)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e9552c560a085c17)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e9552c560a085c17)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e9552c560a085c17)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e9552c560a085c17)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e9552c560a085c17)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e9552c560a085c17)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e9552c560a085c17)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e9552c560a085c17)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e9552c560a085c17)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e9552c560a085c17)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e9552c560a085c17)]
    fn reference_e9552c560a085c17(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e9552c560a085c17"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2d2dc82627aa70fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2D2DC82627AA70FE, GROUP_NAME, "count_rust_html_2d2dc82627aa70fe")]
    #[bench::empty(args = (0usize), setup = setup_rust_2d2dc82627aa70fe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2d2dc82627aa70fe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2d2dc82627aa70fe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2d2dc82627aa70fe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2d2dc82627aa70fe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2d2dc82627aa70fe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2d2dc82627aa70fe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2d2dc82627aa70fe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2d2dc82627aa70fe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2d2dc82627aa70fe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2d2dc82627aa70fe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2d2dc82627aa70fe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2d2dc82627aa70fe)]
    fn rust_2d2dc82627aa70fe(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2d2dc82627aa70fe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2d2dc82627aa70fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2D2DC82627AA70FE,
        GROUP_NAME,
        "count_rust_html_2d2dc82627aa70fe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2d2dc82627aa70fe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2d2dc82627aa70fe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2d2dc82627aa70fe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2d2dc82627aa70fe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2d2dc82627aa70fe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2d2dc82627aa70fe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2d2dc82627aa70fe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2d2dc82627aa70fe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2d2dc82627aa70fe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2d2dc82627aa70fe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2d2dc82627aa70fe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2d2dc82627aa70fe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2d2dc82627aa70fe)]
    fn reference_2d2dc82627aa70fe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2d2dc82627aa70fe"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b9c07fafcd328fbe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B9C07FAFCD328FBE, GROUP_NAME, "count_rust_css_b9c07fafcd328fbe")]
    #[bench::empty(args = (0usize), setup = setup_rust_b9c07fafcd328fbe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b9c07fafcd328fbe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b9c07fafcd328fbe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b9c07fafcd328fbe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b9c07fafcd328fbe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b9c07fafcd328fbe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b9c07fafcd328fbe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b9c07fafcd328fbe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b9c07fafcd328fbe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b9c07fafcd328fbe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b9c07fafcd328fbe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b9c07fafcd328fbe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b9c07fafcd328fbe)]
    fn rust_b9c07fafcd328fbe(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b9c07fafcd328fbe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b9c07fafcd328fbe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B9C07FAFCD328FBE,
        GROUP_NAME,
        "count_rust_css_b9c07fafcd328fbe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b9c07fafcd328fbe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b9c07fafcd328fbe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b9c07fafcd328fbe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b9c07fafcd328fbe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b9c07fafcd328fbe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b9c07fafcd328fbe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b9c07fafcd328fbe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b9c07fafcd328fbe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b9c07fafcd328fbe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b9c07fafcd328fbe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b9c07fafcd328fbe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b9c07fafcd328fbe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b9c07fafcd328fbe)]
    fn reference_b9c07fafcd328fbe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b9c07fafcd328fbe"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_645317998bb8127e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_645317998BB8127E,
        GROUP_NAME,
        "count_rust_astro_mdx_645317998bb8127e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_645317998bb8127e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_645317998bb8127e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_645317998bb8127e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_645317998bb8127e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_645317998bb8127e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_645317998bb8127e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_645317998bb8127e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_645317998bb8127e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_645317998bb8127e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_645317998bb8127e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_645317998bb8127e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_645317998bb8127e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_645317998bb8127e)]
    fn rust_645317998bb8127e(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_645317998bb8127e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_645317998bb8127e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_645317998BB8127E,
        GROUP_NAME,
        "count_rust_astro_mdx_645317998bb8127e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_645317998bb8127e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_645317998bb8127e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_645317998bb8127e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_645317998bb8127e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_645317998bb8127e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_645317998bb8127e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_645317998bb8127e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_645317998bb8127e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_645317998bb8127e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_645317998bb8127e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_645317998bb8127e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_645317998bb8127e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_645317998bb8127e)]
    fn reference_645317998bb8127e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_645317998bb8127e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fb082a31e87dfa82(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FB082A31E87DFA82,
        GROUP_NAME,
        "count_rust_cmd_ps1_fb082a31e87dfa82"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fb082a31e87dfa82)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fb082a31e87dfa82)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fb082a31e87dfa82)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fb082a31e87dfa82)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fb082a31e87dfa82)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fb082a31e87dfa82)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fb082a31e87dfa82)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fb082a31e87dfa82)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fb082a31e87dfa82)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fb082a31e87dfa82)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fb082a31e87dfa82)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fb082a31e87dfa82)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fb082a31e87dfa82)]
    fn rust_fb082a31e87dfa82(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fb082a31e87dfa82"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fb082a31e87dfa82(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FB082A31E87DFA82,
        GROUP_NAME,
        "count_rust_cmd_ps1_fb082a31e87dfa82"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fb082a31e87dfa82)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fb082a31e87dfa82)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fb082a31e87dfa82)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fb082a31e87dfa82)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fb082a31e87dfa82)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fb082a31e87dfa82)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fb082a31e87dfa82)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fb082a31e87dfa82)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fb082a31e87dfa82)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fb082a31e87dfa82)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fb082a31e87dfa82)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fb082a31e87dfa82)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fb082a31e87dfa82)]
    fn reference_fb082a31e87dfa82(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fb082a31e87dfa82"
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
                criterion::BenchmarkId::new(RUST_836D012C67F3E2B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_836d012c67f3e2b0(regime);
                    bencher.iter(|| rust_836d012c67f3e2b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_836D012C67F3E2B0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_836d012c67f3e2b0(regime);
                    bencher.iter(|| reference_836d012c67f3e2b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E9D0140E7A8F4C9E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e9d0140e7a8f4c9e(regime);
                    bencher.iter(|| rust_e9d0140e7a8f4c9e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E9D0140E7A8F4C9E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e9d0140e7a8f4c9e(regime);
                    bencher.iter(|| reference_e9d0140e7a8f4c9e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_47B6BD607ACA87BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_47b6bd607aca87be(regime);
                    bencher.iter(|| rust_47b6bd607aca87be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_47B6BD607ACA87BE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_47b6bd607aca87be(regime);
                    bencher.iter(|| reference_47b6bd607aca87be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D6679FF59F47F87F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d6679ff59f47f87f(regime);
                    bencher.iter(|| rust_d6679ff59f47f87f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D6679FF59F47F87F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d6679ff59f47f87f(regime);
                    bencher.iter(|| reference_d6679ff59f47f87f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_07259CFF99547D81.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_07259cff99547d81(regime);
                    bencher.iter(|| rust_07259cff99547d81(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_07259CFF99547D81.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_07259cff99547d81(regime);
                    bencher.iter(|| reference_07259cff99547d81(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F411D10CF212E711.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f411d10cf212e711(regime);
                    bencher.iter(|| rust_f411d10cf212e711(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F411D10CF212E711.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f411d10cf212e711(regime);
                    bencher.iter(|| reference_f411d10cf212e711(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3E7612A2124E54FA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3e7612a2124e54fa(regime);
                    bencher.iter(|| native_3e7612a2124e54fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3E7612A2124E54FA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3e7612a2124e54fa(regime);
                    bencher.iter(|| rust_3e7612a2124e54fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3E7612A2124E54FA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3e7612a2124e54fa(regime);
                    bencher.iter(|| reference_3e7612a2124e54fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8901B1921D2AC7A9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8901b1921d2ac7a9(regime);
                    bencher.iter(|| native_8901b1921d2ac7a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8901B1921D2AC7A9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8901b1921d2ac7a9(regime);
                    bencher.iter(|| rust_8901b1921d2ac7a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8901B1921D2AC7A9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8901b1921d2ac7a9(regime);
                    bencher.iter(|| reference_8901b1921d2ac7a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9CC963EB345DFA83.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9cc963eb345dfa83(regime);
                    bencher.iter(|| native_9cc963eb345dfa83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9CC963EB345DFA83.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9cc963eb345dfa83(regime);
                    bencher.iter(|| rust_9cc963eb345dfa83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9CC963EB345DFA83.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9cc963eb345dfa83(regime);
                    bencher.iter(|| reference_9cc963eb345dfa83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C67F8BFFB2A0A41F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c67f8bffb2a0a41f(regime);
                    bencher.iter(|| native_c67f8bffb2a0a41f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C67F8BFFB2A0A41F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c67f8bffb2a0a41f(regime);
                    bencher.iter(|| rust_c67f8bffb2a0a41f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C67F8BFFB2A0A41F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c67f8bffb2a0a41f(regime);
                    bencher.iter(|| reference_c67f8bffb2a0a41f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3B814DF55ECABF06.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3b814df55ecabf06(regime);
                    bencher.iter(|| native_3b814df55ecabf06(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3B814DF55ECABF06.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3b814df55ecabf06(regime);
                    bencher.iter(|| rust_3b814df55ecabf06(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3B814DF55ECABF06.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3b814df55ecabf06(regime);
                    bencher.iter(|| reference_3b814df55ecabf06(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8AAF57B97C7AD96A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8aaf57b97c7ad96a(regime);
                    bencher.iter(|| native_8aaf57b97c7ad96a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8AAF57B97C7AD96A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8aaf57b97c7ad96a(regime);
                    bencher.iter(|| rust_8aaf57b97c7ad96a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8AAF57B97C7AD96A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8aaf57b97c7ad96a(regime);
                    bencher.iter(|| reference_8aaf57b97c7ad96a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C8CCD129020F7F08.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c8ccd129020f7f08(regime);
                    bencher.iter(|| native_c8ccd129020f7f08(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C8CCD129020F7F08.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c8ccd129020f7f08(regime);
                    bencher.iter(|| rust_c8ccd129020f7f08(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C8CCD129020F7F08.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c8ccd129020f7f08(regime);
                    bencher.iter(|| reference_c8ccd129020f7f08(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_18110016FA8022C4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_18110016fa8022c4(regime);
                    bencher.iter(|| native_18110016fa8022c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_18110016FA8022C4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_18110016fa8022c4(regime);
                    bencher.iter(|| rust_18110016fa8022c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_18110016FA8022C4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_18110016fa8022c4(regime);
                    bencher.iter(|| reference_18110016fa8022c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4506FC902B3DD2CF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4506fc902b3dd2cf(regime);
                    bencher.iter(|| native_4506fc902b3dd2cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4506FC902B3DD2CF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4506fc902b3dd2cf(regime);
                    bencher.iter(|| rust_4506fc902b3dd2cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4506FC902B3DD2CF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4506fc902b3dd2cf(regime);
                    bencher.iter(|| reference_4506fc902b3dd2cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E1EAF80DA40E1A28.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e1eaf80da40e1a28(regime);
                    bencher.iter(|| rust_e1eaf80da40e1a28(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E1EAF80DA40E1A28.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e1eaf80da40e1a28(regime);
                    bencher.iter(|| reference_e1eaf80da40e1a28(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4DFC675540AE9F33.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4dfc675540ae9f33(regime);
                    bencher.iter(|| rust_4dfc675540ae9f33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4DFC675540AE9F33.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4dfc675540ae9f33(regime);
                    bencher.iter(|| reference_4dfc675540ae9f33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8C8AAD8B979C77D6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8c8aad8b979c77d6(regime);
                    bencher.iter(|| rust_8c8aad8b979c77d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8C8AAD8B979C77D6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8c8aad8b979c77d6(regime);
                    bencher.iter(|| reference_8c8aad8b979c77d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AB947666962AD76B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ab947666962ad76b(regime);
                    bencher.iter(|| rust_ab947666962ad76b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AB947666962AD76B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ab947666962ad76b(regime);
                    bencher.iter(|| reference_ab947666962ad76b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_97FC04CD8C09C3B8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_97fc04cd8c09c3b8(regime);
                    bencher.iter(|| rust_97fc04cd8c09c3b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_97FC04CD8C09C3B8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_97fc04cd8c09c3b8(regime);
                    bencher.iter(|| reference_97fc04cd8c09c3b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0664FD88417501F4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0664fd88417501f4(regime);
                    bencher.iter(|| rust_0664fd88417501f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0664FD88417501F4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0664fd88417501f4(regime);
                    bencher.iter(|| reference_0664fd88417501f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F08C472E001D04C4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f08c472e001d04c4(regime);
                    bencher.iter(|| native_f08c472e001d04c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F08C472E001D04C4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f08c472e001d04c4(regime);
                    bencher.iter(|| rust_f08c472e001d04c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F08C472E001D04C4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f08c472e001d04c4(regime);
                    bencher.iter(|| reference_f08c472e001d04c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9A6C6FF31B9A51D9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9a6c6ff31b9a51d9(regime);
                    bencher.iter(|| rust_9a6c6ff31b9a51d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9A6C6FF31B9A51D9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9a6c6ff31b9a51d9(regime);
                    bencher.iter(|| reference_9a6c6ff31b9a51d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_575D349D2D5DE83F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_575d349d2d5de83f(regime);
                    bencher.iter(|| rust_575d349d2d5de83f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_575D349D2D5DE83F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_575d349d2d5de83f(regime);
                    bencher.iter(|| reference_575d349d2d5de83f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B394006FA651E133.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b394006fa651e133(regime);
                    bencher.iter(|| rust_b394006fa651e133(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B394006FA651E133.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b394006fa651e133(regime);
                    bencher.iter(|| reference_b394006fa651e133(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_02C40C5B910D1D8E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_02c40c5b910d1d8e(regime);
                    bencher.iter(|| rust_02c40c5b910d1d8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_02C40C5B910D1D8E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_02c40c5b910d1d8e(regime);
                    bencher.iter(|| reference_02c40c5b910d1d8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_40DEA604A71DAE6C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_40dea604a71dae6c(regime);
                    bencher.iter(|| rust_40dea604a71dae6c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_40DEA604A71DAE6C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_40dea604a71dae6c(regime);
                    bencher.iter(|| reference_40dea604a71dae6c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E9552C560A085C17.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e9552c560a085c17(regime);
                    bencher.iter(|| rust_e9552c560a085c17(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E9552C560A085C17.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e9552c560a085c17(regime);
                    bencher.iter(|| reference_e9552c560a085c17(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2D2DC82627AA70FE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2d2dc82627aa70fe(regime);
                    bencher.iter(|| rust_2d2dc82627aa70fe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2D2DC82627AA70FE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2d2dc82627aa70fe(regime);
                    bencher.iter(|| reference_2d2dc82627aa70fe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B9C07FAFCD328FBE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b9c07fafcd328fbe(regime);
                    bencher.iter(|| rust_b9c07fafcd328fbe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B9C07FAFCD328FBE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b9c07fafcd328fbe(regime);
                    bencher.iter(|| reference_b9c07fafcd328fbe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_645317998BB8127E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_645317998bb8127e(regime);
                    bencher.iter(|| rust_645317998bb8127e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_645317998BB8127E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_645317998bb8127e(regime);
                    bencher.iter(|| reference_645317998bb8127e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FB082A31E87DFA82.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fb082a31e87dfa82(regime);
                    bencher.iter(|| rust_fb082a31e87dfa82(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FB082A31E87DFA82.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fb082a31e87dfa82(regime);
                    bencher.iter(|| reference_fb082a31e87dfa82(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_836D012C67F3E2B0 , REFERENCE_836D012C67F3E2B0 , RUST_E9D0140E7A8F4C9E , REFERENCE_E9D0140E7A8F4C9E , RUST_47B6BD607ACA87BE , REFERENCE_47B6BD607ACA87BE , RUST_D6679FF59F47F87F , REFERENCE_D6679FF59F47F87F , RUST_07259CFF99547D81 , REFERENCE_07259CFF99547D81 , RUST_F411D10CF212E711 , REFERENCE_F411D10CF212E711 , NATIVE_3E7612A2124E54FA , RUST_3E7612A2124E54FA , REFERENCE_3E7612A2124E54FA , NATIVE_8901B1921D2AC7A9 , RUST_8901B1921D2AC7A9 , REFERENCE_8901B1921D2AC7A9 , NATIVE_9CC963EB345DFA83 , RUST_9CC963EB345DFA83 , REFERENCE_9CC963EB345DFA83 , NATIVE_C67F8BFFB2A0A41F , RUST_C67F8BFFB2A0A41F , REFERENCE_C67F8BFFB2A0A41F , NATIVE_3B814DF55ECABF06 , RUST_3B814DF55ECABF06 , REFERENCE_3B814DF55ECABF06 , NATIVE_8AAF57B97C7AD96A , RUST_8AAF57B97C7AD96A , REFERENCE_8AAF57B97C7AD96A , NATIVE_C8CCD129020F7F08 , RUST_C8CCD129020F7F08 , REFERENCE_C8CCD129020F7F08 , NATIVE_18110016FA8022C4 , RUST_18110016FA8022C4 , REFERENCE_18110016FA8022C4 , NATIVE_4506FC902B3DD2CF , RUST_4506FC902B3DD2CF , REFERENCE_4506FC902B3DD2CF , RUST_E1EAF80DA40E1A28 , REFERENCE_E1EAF80DA40E1A28 , RUST_4DFC675540AE9F33 , REFERENCE_4DFC675540AE9F33 , RUST_8C8AAD8B979C77D6 , REFERENCE_8C8AAD8B979C77D6 , RUST_AB947666962AD76B , REFERENCE_AB947666962AD76B , RUST_97FC04CD8C09C3B8 , REFERENCE_97FC04CD8C09C3B8 , RUST_0664FD88417501F4 , REFERENCE_0664FD88417501F4 , NATIVE_F08C472E001D04C4 , RUST_F08C472E001D04C4 , REFERENCE_F08C472E001D04C4 , RUST_9A6C6FF31B9A51D9 , REFERENCE_9A6C6FF31B9A51D9 , RUST_575D349D2D5DE83F , REFERENCE_575D349D2D5DE83F , RUST_B394006FA651E133 , REFERENCE_B394006FA651E133 , RUST_02C40C5B910D1D8E , REFERENCE_02C40C5B910D1D8E , RUST_40DEA604A71DAE6C , REFERENCE_40DEA604A71DAE6C , RUST_E9552C560A085C17 , REFERENCE_E9552C560A085C17 , RUST_2D2DC82627AA70FE , REFERENCE_2D2DC82627AA70FE , RUST_B9C07FAFCD328FBE , REFERENCE_B9C07FAFCD328FBE , RUST_645317998BB8127E , REFERENCE_645317998BB8127E , RUST_FB082A31E87DFA82 , REFERENCE_FB082A31E87DFA82] , } , } ,);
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
