//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_alternation_ascii_anchored_006";
regexity::regex!(
    Native0,
    "\\.(spec|test)\\.(js|ts|jsx|tsx|mjs|mts|cjs|cts)$",
    dialect = JavaScript
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "\\.(spec|test)\\.(js|ts|jsx|tsx|mjs|mts|cjs|cts)$",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "\\.(css|less|scss)$", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "\\.(css|less|scss)$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "\\.(astro|svelte|vue)$", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "\\.(astro|svelte|vue)$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    ":(?<id>cert|key|ca)(?<kind>file)?$",
    dialect = JavaScript
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, ":(?<id>cert|key|ca)(?<kind>file)?$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "-(dev|beta|rc)(?:[.-]|$)", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "-(dev|beta|rc)(?:[.-]|$)", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    ":(?<key>_auth|_authToken|_password|username|tokenHelper)$",
    dialect = JavaScript
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    ":(?<key>_auth|_authToken|_password|username|tokenHelper)$",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "@(import|reference|theme|variant|config|plugin|apply|tailwind)\\b",
    dialect = JavaScript
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "@(import|reference|theme|variant|config|plugin|apply|tailwind)\\b",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "\\.(css|less|sass|scss|styl|stylus|pcss|postcss|sss)(?:$|\\?)",
    dialect = JavaScript
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "\\.(css|less|sass|scss|styl|stylus|pcss|postcss|sss)(?:$|\\?)",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "\\.[mc]?js(\\?|$)", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "\\.[mc]?js(\\?|$)", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "\\.(?:[tj]sx?|[cm][tj]s)$", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "\\.(?:[tj]sx?|[cm][tj]s)$", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "\\.(?:[jt]sx?|m[jt]s|vue|marko|svelte|astro|imba|mdx)(?:$|\\?)",
    dialect = JavaScript
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "\\.(?:[jt]sx?|m[jt]s|vue|marko|svelte|astro|imba|mdx)(?:$|\\?)",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "\\.css(?:$|\\?)", dialect = JavaScript);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "\\.css(?:$|\\?)", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "\\.json(?:$|\\?)", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "\\.json(?:$|\\?)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "\\.git(?:#|$)", dialect = JavaScript);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "\\.git(?:#|$)", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "\\.css(?:\\?|$)", dialect = JavaScript);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "\\.css(?:\\?|$)", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "\\.(?:cjs|cts)$", dialect = JavaScript);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "\\.(?:cjs|cts)$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "\\.(?:mjs|mts)$", dialect = JavaScript);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "\\.(?:mjs|mts)$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "\\.(?:html|htm)$", dialect = JavaScript);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "\\.(?:html|htm)$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "\\.(?:bat|cmd)$", dialect = JavaScript);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "\\.(?:bat|cmd)$", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "@(?:type|satisfies)\\b", dialect = JavaScript);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "@(?:type|satisfies)\\b", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "\\.(?:map|json)(?:$|\\?)", dialect = JavaScript);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "\\.(?:map|json)(?:$|\\?)", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "\\.(?:tgz|tar\\.gz|tar)$", dialect = JavaScript);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "\\.(?:tgz|tar\\.gz|tar)$", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "\\.(?:json|json5|wasm)$", dialect = JavaScript);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "\\.(?:json|json5|wasm)$", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "\\.(?:ts|mts|cts)$", dialect = JavaScript);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "\\.(?:ts|mts|cts)$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "@(?:charset|import|namespace)\\b",
    dialect = JavaScript
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "@(?:charset|import|namespace)\\b", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "\\.(?:js|mjs|cjs|jsx)$", dialect = JavaScript);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "\\.(?:js|mjs|cjs|jsx)$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "@(?:charset|import|layer|namespace)\\b",
    dialect = JavaScript
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "@(?:charset|import|layer|namespace)\\b",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "\\.(?:html|vue|svelte|astro|imba)$",
    dialect = JavaScript
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "\\.(?:html|vue|svelte|astro|imba)$", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "\\.(?:js|mjs|cjs|jsx|tsx)$", dialect = JavaScript);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "\\.(?:js|mjs|cjs|jsx|tsx)$", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "\\.(?:js|mjs|cjs|jsx|ts|mts|cts|tsx)$",
    dialect = JavaScript
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "\\.(?:js|mjs|cjs|jsx|ts|mts|cts|tsx)$",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "\\.(?:css|less|sass|scss|styl|stylus|pcss|postcss|sss)$",
    dialect = JavaScript
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "\\.(?:css|less|sass|scss|styl|stylus|pcss|postcss|sss)$",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "(?:(?:Call|Class|Function|Member|New|Yield)Expression|Statement|Declaration)$",
    dialect = JavaScript
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "(?:(?:Call|Class|Function|Member|New|Yield)Expression|Statement|Declaration)$",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 6658usize,
        id: "1f5b8d7d2e522be0",
        pattern: "\\.(spec|test)\\.(js|ts|jsx|tsx|mjs|mts|cjs|cts)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright/src/worker/testInfo.ts",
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
        index: 6642usize,
        id: "3cbccecbcd8919aa",
        pattern: "\\.(css|less|scss)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright/src/transform/babelBundle.ts",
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
        index: 6636usize,
        id: "dad1327522477142",
        pattern: "\\.(astro|svelte|vue)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/vite-plugin-hmr-reload/index.ts",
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
        index: 3713usize,
        id: "e0c10d92d3a899c8",
        pattern: ":(?<id>cert|key|ca)(?<kind>file)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/config/reader/src/getNetworkConfigs.ts",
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
        index: 3306usize,
        id: "64676bbb869b2fe8",
        pattern: "-(dev|beta|rc)(?:[.-]|$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/TypeScript/blob/5739027c9a7df24e27123f453a50c011b37717b6/Herebyfile.mjs",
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
        index: 3714usize,
        id: "2fa6d55e92f67536",
        pattern: ":(?<key>_auth|_authToken|_password|username|tokenHelper)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/config/reader/src/getNetworkConfigs.ts",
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
        index: 4535usize,
        id: "be19f7c8bdfc9831",
        pattern: "@(import|reference|theme|variant|config|plugin|apply|tailwind)\\b",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-turbopack/src/index.ts",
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
        index: 6640usize,
        id: "1b856ed20d28e990",
        pattern: "\\.(css|less|sass|scss|styl|stylus|pcss|postcss|sss)(?:$|\\?)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/constants.ts",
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
        index: 6694usize,
        id: "d1c2562506396a6f",
        pattern: "\\.[mc]?js(\\?|$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/config/defaults.js",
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
        index: 6597usize,
        id: "1144268e2ecc5bc8",
        pattern: "\\.(?:[tj]sx?|[cm][tj]s)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/server/middlewares/static.ts",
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
        index: 6595usize,
        id: "bdf0958d8cfef0de",
        pattern: "\\.(?:[jt]sx?|m[jt]s|vue|marko|svelte|astro|imba|mdx)(?:$|\\?)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/utils.ts",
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
        index: 6716usize,
        id: "37f05ad19f4019ed",
        pattern: "\\.css(?:$|\\?)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/SourceMapDevToolPlugin.js",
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
        index: 6739usize,
        id: "fdbd38f73f22069e",
        pattern: "\\.json(?:$|\\?)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/define.ts",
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
        index: 6728usize,
        id: "4424a46230af71fa",
        pattern: "\\.git(?:#|$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/resolving/git-resolver/src/parseBareSpecifier.ts",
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
        index: 6718usize,
        id: "52fe1c3f30be3dcd",
        pattern: "\\.css(?:\\?|$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/WebpackOptionsApply.js",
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
        index: 6601usize,
        id: "106122692a91c927",
        pattern: "\\.(?:cjs|cts)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-js/parse/utilities/source-types.js",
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
        index: 6614usize,
        id: "14be3db1115ffdbf",
        pattern: "\\.(?:mjs|mts)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-js/parse/utilities/source-types.js",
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
        index: 6603usize,
        id: "ec38d7186a1aa177",
        pattern: "\\.(?:html|htm)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/html.ts",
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
        index: 6599usize,
        id: "fb8ec9e6ee5ec53a",
        pattern: "\\.(?:bat|cmd)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/network/auth-header/src/getAuthHeadersFromConfig.ts",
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
        index: 4527usize,
        id: "4e5d965648d3b17a",
        pattern: "@(?:type|satisfies)\\b",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-js/utilities/is-type-cast-comment.js",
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
        index: 6613usize,
        id: "62ff2e710f8b4464",
        pattern: "\\.(?:map|json)(?:$|\\?)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/importAnalysis.ts",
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
        index: 6618usize,
        id: "1b1d47c2b5e02843",
        pattern: "\\.(?:tgz|tar\\.gz|tar)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/deps/status/src/checkDepsStatus.ts",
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
        index: 6605usize,
        id: "e6471c32d0b4f354",
        pattern: "\\.(?:json|json5|wasm)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/optimizer/scan.ts",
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
        index: 6619usize,
        id: "f9a19dbe7414d7d2",
        pattern: "\\.(?:ts|mts|cts)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-js/parse/utilities/jsx-support.js",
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
        index: 4524usize,
        id: "efb7d911af5c7887",
        pattern: "@(?:charset|import|namespace)\\b",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/html/syntax.js",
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
        index: 6607usize,
        id: "757abb2fc0e3c6e5",
        pattern: "\\.(?:js|mjs|cjs|jsx)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/resolve.ts",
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
        index: 4523usize,
        id: "4c1e0d116134764c",
        pattern: "@(?:charset|import|layer|namespace)\\b",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/syntax.js",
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
        index: 6604usize,
        id: "ac4e150352f7191b",
        pattern: "\\.(?:html|vue|svelte|astro|imba)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/optimizer/scan.ts",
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
        index: 6608usize,
        id: "cebf88813a3d9bf6",
        pattern: "\\.(?:js|mjs|cjs|jsx|tsx)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-js/parse/utilities/jsx-support.js",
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
        index: 6609usize,
        id: "a6ec48ae78ce64e1",
        pattern: "\\.(?:js|mjs|cjs|jsx|ts|mts|cts|tsx)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-js/parse/typescript.js",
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
        index: 6602usize,
        id: "ed8fc3df40c2ed26",
        pattern: "\\.(?:css|less|sass|scss|styl|stylus|pcss|postcss|sss)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/vite-plugin-hmr-reload/index.ts",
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
        index: 854usize,
        id: "84a5ddf2b68dd70b",
        pattern: "(?:(?:Call|Class|Function|Member|New|Yield)Expression|Statement|Declaration)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/no-unmodified-loop-condition.js",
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
    fn setup_rust_1f5b8d7d2e522be0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1F5B8D7D2E522BE0,
        GROUP_NAME,
        "count_rust_spec_test_js_ts_1f5b8d7d2e522be0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1f5b8d7d2e522be0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1f5b8d7d2e522be0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1f5b8d7d2e522be0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1f5b8d7d2e522be0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1f5b8d7d2e522be0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1f5b8d7d2e522be0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1f5b8d7d2e522be0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1f5b8d7d2e522be0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1f5b8d7d2e522be0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1f5b8d7d2e522be0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1f5b8d7d2e522be0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1f5b8d7d2e522be0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1f5b8d7d2e522be0)]
    fn rust_1f5b8d7d2e522be0(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1f5b8d7d2e522be0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1f5b8d7d2e522be0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1F5B8D7D2E522BE0,
        GROUP_NAME,
        "count_rust_spec_test_js_ts_1f5b8d7d2e522be0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1f5b8d7d2e522be0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1f5b8d7d2e522be0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1f5b8d7d2e522be0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1f5b8d7d2e522be0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1f5b8d7d2e522be0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1f5b8d7d2e522be0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1f5b8d7d2e522be0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1f5b8d7d2e522be0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1f5b8d7d2e522be0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1f5b8d7d2e522be0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1f5b8d7d2e522be0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1f5b8d7d2e522be0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1f5b8d7d2e522be0)]
    fn reference_1f5b8d7d2e522be0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1f5b8d7d2e522be0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3cbccecbcd8919aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3CBCCECBCD8919AA,
        GROUP_NAME,
        "count_rust_css_less_scss_3cbccecbcd8919aa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3cbccecbcd8919aa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3cbccecbcd8919aa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3cbccecbcd8919aa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3cbccecbcd8919aa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3cbccecbcd8919aa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3cbccecbcd8919aa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3cbccecbcd8919aa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3cbccecbcd8919aa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3cbccecbcd8919aa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3cbccecbcd8919aa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3cbccecbcd8919aa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3cbccecbcd8919aa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3cbccecbcd8919aa)]
    fn rust_3cbccecbcd8919aa(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3cbccecbcd8919aa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3cbccecbcd8919aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3CBCCECBCD8919AA,
        GROUP_NAME,
        "count_rust_css_less_scss_3cbccecbcd8919aa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3cbccecbcd8919aa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3cbccecbcd8919aa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3cbccecbcd8919aa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3cbccecbcd8919aa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3cbccecbcd8919aa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3cbccecbcd8919aa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3cbccecbcd8919aa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3cbccecbcd8919aa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3cbccecbcd8919aa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3cbccecbcd8919aa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3cbccecbcd8919aa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3cbccecbcd8919aa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3cbccecbcd8919aa)]
    fn reference_3cbccecbcd8919aa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3cbccecbcd8919aa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dad1327522477142(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DAD1327522477142,
        GROUP_NAME,
        "count_rust_astro_svelte_vue_dad1327522477142"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dad1327522477142)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dad1327522477142)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dad1327522477142)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dad1327522477142)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dad1327522477142)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dad1327522477142)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dad1327522477142)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dad1327522477142)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dad1327522477142)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dad1327522477142)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dad1327522477142)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dad1327522477142)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dad1327522477142)]
    fn rust_dad1327522477142(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dad1327522477142"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dad1327522477142(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DAD1327522477142,
        GROUP_NAME,
        "count_rust_astro_svelte_vue_dad1327522477142"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dad1327522477142)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dad1327522477142)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dad1327522477142)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dad1327522477142)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dad1327522477142)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dad1327522477142)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dad1327522477142)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dad1327522477142)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dad1327522477142)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dad1327522477142)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dad1327522477142)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dad1327522477142)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dad1327522477142)]
    fn reference_dad1327522477142(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dad1327522477142"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e0c10d92d3a899c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E0C10D92D3A899C8,
        GROUP_NAME,
        "count_rust_id_cert_key_ca_e0c10d92d3a899c8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e0c10d92d3a899c8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e0c10d92d3a899c8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e0c10d92d3a899c8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e0c10d92d3a899c8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e0c10d92d3a899c8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e0c10d92d3a899c8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e0c10d92d3a899c8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e0c10d92d3a899c8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e0c10d92d3a899c8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e0c10d92d3a899c8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e0c10d92d3a899c8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e0c10d92d3a899c8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e0c10d92d3a899c8)]
    fn rust_e0c10d92d3a899c8(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e0c10d92d3a899c8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e0c10d92d3a899c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E0C10D92D3A899C8,
        GROUP_NAME,
        "count_rust_id_cert_key_ca_e0c10d92d3a899c8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e0c10d92d3a899c8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e0c10d92d3a899c8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e0c10d92d3a899c8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e0c10d92d3a899c8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e0c10d92d3a899c8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e0c10d92d3a899c8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e0c10d92d3a899c8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e0c10d92d3a899c8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e0c10d92d3a899c8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e0c10d92d3a899c8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e0c10d92d3a899c8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e0c10d92d3a899c8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e0c10d92d3a899c8)]
    fn reference_e0c10d92d3a899c8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e0c10d92d3a899c8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_64676bbb869b2fe8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_64676BBB869B2FE8,
        GROUP_NAME,
        "count_rust_dev_beta_rc_64676bbb869b2fe8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_64676bbb869b2fe8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_64676bbb869b2fe8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_64676bbb869b2fe8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_64676bbb869b2fe8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_64676bbb869b2fe8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_64676bbb869b2fe8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_64676bbb869b2fe8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_64676bbb869b2fe8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_64676bbb869b2fe8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_64676bbb869b2fe8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_64676bbb869b2fe8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_64676bbb869b2fe8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_64676bbb869b2fe8)]
    fn rust_64676bbb869b2fe8(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_64676bbb869b2fe8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_64676bbb869b2fe8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_64676BBB869B2FE8,
        GROUP_NAME,
        "count_rust_dev_beta_rc_64676bbb869b2fe8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_64676bbb869b2fe8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_64676bbb869b2fe8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_64676bbb869b2fe8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_64676bbb869b2fe8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_64676bbb869b2fe8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_64676bbb869b2fe8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_64676bbb869b2fe8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_64676bbb869b2fe8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_64676bbb869b2fe8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_64676bbb869b2fe8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_64676bbb869b2fe8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_64676bbb869b2fe8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_64676bbb869b2fe8)]
    fn reference_64676bbb869b2fe8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_64676bbb869b2fe8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2fa6d55e92f67536(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2FA6D55E92F67536,
        GROUP_NAME,
        "count_rust_key_auth_authtoken_password_2fa6d55e92f67536"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2fa6d55e92f67536)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2fa6d55e92f67536)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2fa6d55e92f67536)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2fa6d55e92f67536)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2fa6d55e92f67536)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2fa6d55e92f67536)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2fa6d55e92f67536)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2fa6d55e92f67536)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2fa6d55e92f67536)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2fa6d55e92f67536)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2fa6d55e92f67536)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2fa6d55e92f67536)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2fa6d55e92f67536)]
    fn rust_2fa6d55e92f67536(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2fa6d55e92f67536"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2fa6d55e92f67536(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2FA6D55E92F67536,
        GROUP_NAME,
        "count_rust_key_auth_authtoken_password_2fa6d55e92f67536"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2fa6d55e92f67536)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2fa6d55e92f67536)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2fa6d55e92f67536)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2fa6d55e92f67536)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2fa6d55e92f67536)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2fa6d55e92f67536)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2fa6d55e92f67536)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2fa6d55e92f67536)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2fa6d55e92f67536)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2fa6d55e92f67536)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2fa6d55e92f67536)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2fa6d55e92f67536)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2fa6d55e92f67536)]
    fn reference_2fa6d55e92f67536(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2fa6d55e92f67536"
        );
        std::hint::black_box(result)
    }
    fn setup_native_be19f7c8bdfc9831(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BE19F7C8BDFC9831,
        GROUP_NAME,
        "count_javascript_import_reference_theme_varia_be19f7c8bdfc9831"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_be19f7c8bdfc9831)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_be19f7c8bdfc9831)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_be19f7c8bdfc9831)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_be19f7c8bdfc9831)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_be19f7c8bdfc9831)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_be19f7c8bdfc9831)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_be19f7c8bdfc9831)]
    #[bench::zero_run(args = (7usize), setup = setup_native_be19f7c8bdfc9831)]
    #[bench::space_run(args = (8usize), setup = setup_native_be19f7c8bdfc9831)]
    #[bench::newline_run(args = (9usize), setup = setup_native_be19f7c8bdfc9831)]
    #[bench::alternating(args = (10usize), setup = setup_native_be19f7c8bdfc9831)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_be19f7c8bdfc9831)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_be19f7c8bdfc9831)]
    fn native_be19f7c8bdfc9831(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_be19f7c8bdfc9831"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_be19f7c8bdfc9831(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BE19F7C8BDFC9831,
        GROUP_NAME,
        "count_rust_import_reference_theme_varia_be19f7c8bdfc9831"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_be19f7c8bdfc9831)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_be19f7c8bdfc9831)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_be19f7c8bdfc9831)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_be19f7c8bdfc9831)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_be19f7c8bdfc9831)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_be19f7c8bdfc9831)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_be19f7c8bdfc9831)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_be19f7c8bdfc9831)]
    #[bench::space_run(args = (8usize), setup = setup_rust_be19f7c8bdfc9831)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_be19f7c8bdfc9831)]
    #[bench::alternating(args = (10usize), setup = setup_rust_be19f7c8bdfc9831)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_be19f7c8bdfc9831)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_be19f7c8bdfc9831)]
    fn rust_be19f7c8bdfc9831(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_be19f7c8bdfc9831"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_be19f7c8bdfc9831(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BE19F7C8BDFC9831,
        GROUP_NAME,
        "count_rust_import_reference_theme_varia_be19f7c8bdfc9831"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_be19f7c8bdfc9831)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_be19f7c8bdfc9831)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_be19f7c8bdfc9831)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_be19f7c8bdfc9831)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_be19f7c8bdfc9831)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_be19f7c8bdfc9831)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_be19f7c8bdfc9831)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_be19f7c8bdfc9831)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_be19f7c8bdfc9831)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_be19f7c8bdfc9831)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_be19f7c8bdfc9831)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_be19f7c8bdfc9831)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_be19f7c8bdfc9831)]
    fn reference_be19f7c8bdfc9831(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_be19f7c8bdfc9831"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1b856ed20d28e990(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1B856ED20D28E990,
        GROUP_NAME,
        "count_rust_css_less_sass_scss_1b856ed20d28e990"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1b856ed20d28e990)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1b856ed20d28e990)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1b856ed20d28e990)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1b856ed20d28e990)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1b856ed20d28e990)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1b856ed20d28e990)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1b856ed20d28e990)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1b856ed20d28e990)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1b856ed20d28e990)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1b856ed20d28e990)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1b856ed20d28e990)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1b856ed20d28e990)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1b856ed20d28e990)]
    fn rust_1b856ed20d28e990(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1b856ed20d28e990"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1b856ed20d28e990(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1B856ED20D28E990,
        GROUP_NAME,
        "count_rust_css_less_sass_scss_1b856ed20d28e990"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1b856ed20d28e990)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1b856ed20d28e990)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1b856ed20d28e990)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1b856ed20d28e990)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1b856ed20d28e990)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1b856ed20d28e990)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1b856ed20d28e990)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1b856ed20d28e990)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1b856ed20d28e990)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1b856ed20d28e990)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1b856ed20d28e990)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1b856ed20d28e990)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1b856ed20d28e990)]
    fn reference_1b856ed20d28e990(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1b856ed20d28e990"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d1c2562506396a6f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D1C2562506396A6F, GROUP_NAME, "count_rust_mc_js_d1c2562506396a6f")]
    #[bench::empty(args = (0usize), setup = setup_rust_d1c2562506396a6f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d1c2562506396a6f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d1c2562506396a6f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d1c2562506396a6f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d1c2562506396a6f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d1c2562506396a6f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d1c2562506396a6f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d1c2562506396a6f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d1c2562506396a6f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d1c2562506396a6f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d1c2562506396a6f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d1c2562506396a6f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d1c2562506396a6f)]
    fn rust_d1c2562506396a6f(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d1c2562506396a6f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d1c2562506396a6f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D1C2562506396A6F,
        GROUP_NAME,
        "count_rust_mc_js_d1c2562506396a6f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d1c2562506396a6f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d1c2562506396a6f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d1c2562506396a6f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d1c2562506396a6f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d1c2562506396a6f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d1c2562506396a6f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d1c2562506396a6f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d1c2562506396a6f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d1c2562506396a6f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d1c2562506396a6f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d1c2562506396a6f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d1c2562506396a6f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d1c2562506396a6f)]
    fn reference_d1c2562506396a6f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d1c2562506396a6f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1144268e2ecc5bc8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1144268E2ECC5BC8,
        GROUP_NAME,
        "count_rust_tj_sx_cm_tj_1144268e2ecc5bc8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1144268e2ecc5bc8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1144268e2ecc5bc8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1144268e2ecc5bc8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1144268e2ecc5bc8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1144268e2ecc5bc8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1144268e2ecc5bc8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1144268e2ecc5bc8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1144268e2ecc5bc8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1144268e2ecc5bc8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1144268e2ecc5bc8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1144268e2ecc5bc8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1144268e2ecc5bc8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1144268e2ecc5bc8)]
    fn rust_1144268e2ecc5bc8(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1144268e2ecc5bc8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1144268e2ecc5bc8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1144268E2ECC5BC8,
        GROUP_NAME,
        "count_rust_tj_sx_cm_tj_1144268e2ecc5bc8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1144268e2ecc5bc8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1144268e2ecc5bc8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1144268e2ecc5bc8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1144268e2ecc5bc8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1144268e2ecc5bc8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1144268e2ecc5bc8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1144268e2ecc5bc8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1144268e2ecc5bc8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1144268e2ecc5bc8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1144268e2ecc5bc8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1144268e2ecc5bc8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1144268e2ecc5bc8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1144268e2ecc5bc8)]
    fn reference_1144268e2ecc5bc8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1144268e2ecc5bc8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bdf0958d8cfef0de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BDF0958D8CFEF0DE,
        GROUP_NAME,
        "count_rust_jt_sx_m_jt_bdf0958d8cfef0de"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bdf0958d8cfef0de)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bdf0958d8cfef0de)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bdf0958d8cfef0de)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bdf0958d8cfef0de)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bdf0958d8cfef0de)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bdf0958d8cfef0de)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bdf0958d8cfef0de)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bdf0958d8cfef0de)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bdf0958d8cfef0de)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bdf0958d8cfef0de)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bdf0958d8cfef0de)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bdf0958d8cfef0de)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bdf0958d8cfef0de)]
    fn rust_bdf0958d8cfef0de(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bdf0958d8cfef0de"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bdf0958d8cfef0de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BDF0958D8CFEF0DE,
        GROUP_NAME,
        "count_rust_jt_sx_m_jt_bdf0958d8cfef0de"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bdf0958d8cfef0de)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bdf0958d8cfef0de)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bdf0958d8cfef0de)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bdf0958d8cfef0de)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bdf0958d8cfef0de)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bdf0958d8cfef0de)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bdf0958d8cfef0de)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bdf0958d8cfef0de)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bdf0958d8cfef0de)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bdf0958d8cfef0de)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bdf0958d8cfef0de)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bdf0958d8cfef0de)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bdf0958d8cfef0de)]
    fn reference_bdf0958d8cfef0de(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bdf0958d8cfef0de"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_37f05ad19f4019ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_37F05AD19F4019ED, GROUP_NAME, "count_rust_css_37f05ad19f4019ed")]
    #[bench::empty(args = (0usize), setup = setup_rust_37f05ad19f4019ed)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_37f05ad19f4019ed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_37f05ad19f4019ed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_37f05ad19f4019ed)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_37f05ad19f4019ed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_37f05ad19f4019ed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_37f05ad19f4019ed)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_37f05ad19f4019ed)]
    #[bench::space_run(args = (8usize), setup = setup_rust_37f05ad19f4019ed)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_37f05ad19f4019ed)]
    #[bench::alternating(args = (10usize), setup = setup_rust_37f05ad19f4019ed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_37f05ad19f4019ed)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_37f05ad19f4019ed)]
    fn rust_37f05ad19f4019ed(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_37f05ad19f4019ed"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_37f05ad19f4019ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_37F05AD19F4019ED,
        GROUP_NAME,
        "count_rust_css_37f05ad19f4019ed"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_37f05ad19f4019ed)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_37f05ad19f4019ed)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_37f05ad19f4019ed)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_37f05ad19f4019ed)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_37f05ad19f4019ed)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_37f05ad19f4019ed)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_37f05ad19f4019ed)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_37f05ad19f4019ed)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_37f05ad19f4019ed)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_37f05ad19f4019ed)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_37f05ad19f4019ed)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_37f05ad19f4019ed)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_37f05ad19f4019ed)]
    fn reference_37f05ad19f4019ed(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_37f05ad19f4019ed"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fdbd38f73f22069e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_FDBD38F73F22069E, GROUP_NAME, "count_rust_json_fdbd38f73f22069e")]
    #[bench::empty(args = (0usize), setup = setup_rust_fdbd38f73f22069e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fdbd38f73f22069e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fdbd38f73f22069e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fdbd38f73f22069e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fdbd38f73f22069e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fdbd38f73f22069e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fdbd38f73f22069e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fdbd38f73f22069e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fdbd38f73f22069e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fdbd38f73f22069e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fdbd38f73f22069e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fdbd38f73f22069e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fdbd38f73f22069e)]
    fn rust_fdbd38f73f22069e(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fdbd38f73f22069e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fdbd38f73f22069e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FDBD38F73F22069E,
        GROUP_NAME,
        "count_rust_json_fdbd38f73f22069e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fdbd38f73f22069e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fdbd38f73f22069e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fdbd38f73f22069e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fdbd38f73f22069e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fdbd38f73f22069e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fdbd38f73f22069e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fdbd38f73f22069e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fdbd38f73f22069e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fdbd38f73f22069e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fdbd38f73f22069e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fdbd38f73f22069e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fdbd38f73f22069e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fdbd38f73f22069e)]
    fn reference_fdbd38f73f22069e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fdbd38f73f22069e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4424a46230af71fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_4424A46230AF71FA, GROUP_NAME, "count_rust_git_4424a46230af71fa")]
    #[bench::empty(args = (0usize), setup = setup_rust_4424a46230af71fa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4424a46230af71fa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4424a46230af71fa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4424a46230af71fa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4424a46230af71fa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4424a46230af71fa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4424a46230af71fa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4424a46230af71fa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4424a46230af71fa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4424a46230af71fa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4424a46230af71fa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4424a46230af71fa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4424a46230af71fa)]
    fn rust_4424a46230af71fa(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4424a46230af71fa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4424a46230af71fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4424A46230AF71FA,
        GROUP_NAME,
        "count_rust_git_4424a46230af71fa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4424a46230af71fa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4424a46230af71fa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4424a46230af71fa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4424a46230af71fa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4424a46230af71fa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4424a46230af71fa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4424a46230af71fa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4424a46230af71fa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4424a46230af71fa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4424a46230af71fa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4424a46230af71fa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4424a46230af71fa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4424a46230af71fa)]
    fn reference_4424a46230af71fa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4424a46230af71fa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_52fe1c3f30be3dcd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_52FE1C3F30BE3DCD, GROUP_NAME, "count_rust_css_52fe1c3f30be3dcd")]
    #[bench::empty(args = (0usize), setup = setup_rust_52fe1c3f30be3dcd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_52fe1c3f30be3dcd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_52fe1c3f30be3dcd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_52fe1c3f30be3dcd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_52fe1c3f30be3dcd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_52fe1c3f30be3dcd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_52fe1c3f30be3dcd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_52fe1c3f30be3dcd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_52fe1c3f30be3dcd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_52fe1c3f30be3dcd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_52fe1c3f30be3dcd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_52fe1c3f30be3dcd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_52fe1c3f30be3dcd)]
    fn rust_52fe1c3f30be3dcd(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_52fe1c3f30be3dcd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_52fe1c3f30be3dcd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_52FE1C3F30BE3DCD,
        GROUP_NAME,
        "count_rust_css_52fe1c3f30be3dcd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_52fe1c3f30be3dcd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_52fe1c3f30be3dcd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_52fe1c3f30be3dcd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_52fe1c3f30be3dcd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_52fe1c3f30be3dcd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_52fe1c3f30be3dcd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_52fe1c3f30be3dcd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_52fe1c3f30be3dcd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_52fe1c3f30be3dcd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_52fe1c3f30be3dcd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_52fe1c3f30be3dcd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_52fe1c3f30be3dcd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_52fe1c3f30be3dcd)]
    fn reference_52fe1c3f30be3dcd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_52fe1c3f30be3dcd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_106122692a91c927(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_106122692A91C927,
        GROUP_NAME,
        "count_rust_cjs_cts_106122692a91c927"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_106122692a91c927)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_106122692a91c927)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_106122692a91c927)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_106122692a91c927)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_106122692a91c927)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_106122692a91c927)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_106122692a91c927)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_106122692a91c927)]
    #[bench::space_run(args = (8usize), setup = setup_rust_106122692a91c927)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_106122692a91c927)]
    #[bench::alternating(args = (10usize), setup = setup_rust_106122692a91c927)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_106122692a91c927)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_106122692a91c927)]
    fn rust_106122692a91c927(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_106122692a91c927"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_106122692a91c927(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_106122692A91C927,
        GROUP_NAME,
        "count_rust_cjs_cts_106122692a91c927"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_106122692a91c927)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_106122692a91c927)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_106122692a91c927)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_106122692a91c927)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_106122692a91c927)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_106122692a91c927)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_106122692a91c927)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_106122692a91c927)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_106122692a91c927)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_106122692a91c927)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_106122692a91c927)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_106122692a91c927)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_106122692a91c927)]
    fn reference_106122692a91c927(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_106122692a91c927"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_14be3db1115ffdbf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_14BE3DB1115FFDBF,
        GROUP_NAME,
        "count_rust_mjs_mts_14be3db1115ffdbf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_14be3db1115ffdbf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_14be3db1115ffdbf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_14be3db1115ffdbf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_14be3db1115ffdbf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_14be3db1115ffdbf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_14be3db1115ffdbf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_14be3db1115ffdbf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_14be3db1115ffdbf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_14be3db1115ffdbf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_14be3db1115ffdbf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_14be3db1115ffdbf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_14be3db1115ffdbf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_14be3db1115ffdbf)]
    fn rust_14be3db1115ffdbf(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_14be3db1115ffdbf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_14be3db1115ffdbf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_14BE3DB1115FFDBF,
        GROUP_NAME,
        "count_rust_mjs_mts_14be3db1115ffdbf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_14be3db1115ffdbf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_14be3db1115ffdbf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_14be3db1115ffdbf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_14be3db1115ffdbf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_14be3db1115ffdbf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_14be3db1115ffdbf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_14be3db1115ffdbf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_14be3db1115ffdbf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_14be3db1115ffdbf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_14be3db1115ffdbf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_14be3db1115ffdbf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_14be3db1115ffdbf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_14be3db1115ffdbf)]
    fn reference_14be3db1115ffdbf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_14be3db1115ffdbf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ec38d7186a1aa177(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EC38D7186A1AA177,
        GROUP_NAME,
        "count_rust_html_htm_ec38d7186a1aa177"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ec38d7186a1aa177)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ec38d7186a1aa177)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ec38d7186a1aa177)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ec38d7186a1aa177)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ec38d7186a1aa177)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ec38d7186a1aa177)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ec38d7186a1aa177)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ec38d7186a1aa177)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ec38d7186a1aa177)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ec38d7186a1aa177)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ec38d7186a1aa177)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ec38d7186a1aa177)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ec38d7186a1aa177)]
    fn rust_ec38d7186a1aa177(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ec38d7186a1aa177"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ec38d7186a1aa177(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EC38D7186A1AA177,
        GROUP_NAME,
        "count_rust_html_htm_ec38d7186a1aa177"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ec38d7186a1aa177)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ec38d7186a1aa177)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ec38d7186a1aa177)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ec38d7186a1aa177)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ec38d7186a1aa177)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ec38d7186a1aa177)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ec38d7186a1aa177)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ec38d7186a1aa177)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ec38d7186a1aa177)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ec38d7186a1aa177)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ec38d7186a1aa177)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ec38d7186a1aa177)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ec38d7186a1aa177)]
    fn reference_ec38d7186a1aa177(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ec38d7186a1aa177"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fb8ec9e6ee5ec53a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FB8EC9E6EE5EC53A,
        GROUP_NAME,
        "count_rust_bat_cmd_fb8ec9e6ee5ec53a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fb8ec9e6ee5ec53a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fb8ec9e6ee5ec53a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fb8ec9e6ee5ec53a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fb8ec9e6ee5ec53a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fb8ec9e6ee5ec53a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fb8ec9e6ee5ec53a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fb8ec9e6ee5ec53a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fb8ec9e6ee5ec53a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fb8ec9e6ee5ec53a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fb8ec9e6ee5ec53a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fb8ec9e6ee5ec53a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fb8ec9e6ee5ec53a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fb8ec9e6ee5ec53a)]
    fn rust_fb8ec9e6ee5ec53a(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fb8ec9e6ee5ec53a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fb8ec9e6ee5ec53a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FB8EC9E6EE5EC53A,
        GROUP_NAME,
        "count_rust_bat_cmd_fb8ec9e6ee5ec53a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fb8ec9e6ee5ec53a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fb8ec9e6ee5ec53a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fb8ec9e6ee5ec53a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fb8ec9e6ee5ec53a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fb8ec9e6ee5ec53a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fb8ec9e6ee5ec53a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fb8ec9e6ee5ec53a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fb8ec9e6ee5ec53a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fb8ec9e6ee5ec53a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fb8ec9e6ee5ec53a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fb8ec9e6ee5ec53a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fb8ec9e6ee5ec53a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fb8ec9e6ee5ec53a)]
    fn reference_fb8ec9e6ee5ec53a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fb8ec9e6ee5ec53a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4e5d965648d3b17a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4E5D965648D3B17A,
        GROUP_NAME,
        "count_javascript_type_satisfies_b_4e5d965648d3b17a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4e5d965648d3b17a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4e5d965648d3b17a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4e5d965648d3b17a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4e5d965648d3b17a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4e5d965648d3b17a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4e5d965648d3b17a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4e5d965648d3b17a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4e5d965648d3b17a)]
    #[bench::space_run(args = (8usize), setup = setup_native_4e5d965648d3b17a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4e5d965648d3b17a)]
    #[bench::alternating(args = (10usize), setup = setup_native_4e5d965648d3b17a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4e5d965648d3b17a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4e5d965648d3b17a)]
    fn native_4e5d965648d3b17a(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4e5d965648d3b17a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4e5d965648d3b17a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4E5D965648D3B17A,
        GROUP_NAME,
        "count_rust_type_satisfies_b_4e5d965648d3b17a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4e5d965648d3b17a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4e5d965648d3b17a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4e5d965648d3b17a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4e5d965648d3b17a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4e5d965648d3b17a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4e5d965648d3b17a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4e5d965648d3b17a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4e5d965648d3b17a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4e5d965648d3b17a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4e5d965648d3b17a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4e5d965648d3b17a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4e5d965648d3b17a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4e5d965648d3b17a)]
    fn rust_4e5d965648d3b17a(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4e5d965648d3b17a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4e5d965648d3b17a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4E5D965648D3B17A,
        GROUP_NAME,
        "count_rust_type_satisfies_b_4e5d965648d3b17a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4e5d965648d3b17a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4e5d965648d3b17a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4e5d965648d3b17a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4e5d965648d3b17a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4e5d965648d3b17a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4e5d965648d3b17a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4e5d965648d3b17a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4e5d965648d3b17a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4e5d965648d3b17a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4e5d965648d3b17a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4e5d965648d3b17a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4e5d965648d3b17a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4e5d965648d3b17a)]
    fn reference_4e5d965648d3b17a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4e5d965648d3b17a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_62ff2e710f8b4464(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_62FF2E710F8B4464,
        GROUP_NAME,
        "count_rust_map_json_62ff2e710f8b4464"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_62ff2e710f8b4464)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_62ff2e710f8b4464)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_62ff2e710f8b4464)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_62ff2e710f8b4464)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_62ff2e710f8b4464)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_62ff2e710f8b4464)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_62ff2e710f8b4464)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_62ff2e710f8b4464)]
    #[bench::space_run(args = (8usize), setup = setup_rust_62ff2e710f8b4464)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_62ff2e710f8b4464)]
    #[bench::alternating(args = (10usize), setup = setup_rust_62ff2e710f8b4464)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_62ff2e710f8b4464)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_62ff2e710f8b4464)]
    fn rust_62ff2e710f8b4464(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_62ff2e710f8b4464"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_62ff2e710f8b4464(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_62FF2E710F8B4464,
        GROUP_NAME,
        "count_rust_map_json_62ff2e710f8b4464"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_62ff2e710f8b4464)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_62ff2e710f8b4464)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_62ff2e710f8b4464)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_62ff2e710f8b4464)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_62ff2e710f8b4464)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_62ff2e710f8b4464)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_62ff2e710f8b4464)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_62ff2e710f8b4464)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_62ff2e710f8b4464)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_62ff2e710f8b4464)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_62ff2e710f8b4464)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_62ff2e710f8b4464)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_62ff2e710f8b4464)]
    fn reference_62ff2e710f8b4464(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_62ff2e710f8b4464"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1b1d47c2b5e02843(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1B1D47C2B5E02843,
        GROUP_NAME,
        "count_rust_tgz_tar_gz_tar_1b1d47c2b5e02843"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1b1d47c2b5e02843)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1b1d47c2b5e02843)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1b1d47c2b5e02843)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1b1d47c2b5e02843)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1b1d47c2b5e02843)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1b1d47c2b5e02843)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1b1d47c2b5e02843)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1b1d47c2b5e02843)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1b1d47c2b5e02843)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1b1d47c2b5e02843)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1b1d47c2b5e02843)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1b1d47c2b5e02843)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1b1d47c2b5e02843)]
    fn rust_1b1d47c2b5e02843(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1b1d47c2b5e02843"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1b1d47c2b5e02843(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1B1D47C2B5E02843,
        GROUP_NAME,
        "count_rust_tgz_tar_gz_tar_1b1d47c2b5e02843"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1b1d47c2b5e02843)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1b1d47c2b5e02843)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1b1d47c2b5e02843)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1b1d47c2b5e02843)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1b1d47c2b5e02843)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1b1d47c2b5e02843)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1b1d47c2b5e02843)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1b1d47c2b5e02843)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1b1d47c2b5e02843)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1b1d47c2b5e02843)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1b1d47c2b5e02843)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1b1d47c2b5e02843)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1b1d47c2b5e02843)]
    fn reference_1b1d47c2b5e02843(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1b1d47c2b5e02843"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e6471c32d0b4f354(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E6471C32D0B4F354,
        GROUP_NAME,
        "count_rust_json_json5_wasm_e6471c32d0b4f354"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e6471c32d0b4f354)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e6471c32d0b4f354)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e6471c32d0b4f354)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e6471c32d0b4f354)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e6471c32d0b4f354)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e6471c32d0b4f354)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e6471c32d0b4f354)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e6471c32d0b4f354)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e6471c32d0b4f354)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e6471c32d0b4f354)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e6471c32d0b4f354)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e6471c32d0b4f354)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e6471c32d0b4f354)]
    fn rust_e6471c32d0b4f354(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e6471c32d0b4f354"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e6471c32d0b4f354(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E6471C32D0B4F354,
        GROUP_NAME,
        "count_rust_json_json5_wasm_e6471c32d0b4f354"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e6471c32d0b4f354)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e6471c32d0b4f354)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e6471c32d0b4f354)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e6471c32d0b4f354)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e6471c32d0b4f354)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e6471c32d0b4f354)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e6471c32d0b4f354)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e6471c32d0b4f354)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e6471c32d0b4f354)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e6471c32d0b4f354)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e6471c32d0b4f354)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e6471c32d0b4f354)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e6471c32d0b4f354)]
    fn reference_e6471c32d0b4f354(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e6471c32d0b4f354"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f9a19dbe7414d7d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F9A19DBE7414D7D2,
        GROUP_NAME,
        "count_rust_ts_mts_cts_f9a19dbe7414d7d2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f9a19dbe7414d7d2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f9a19dbe7414d7d2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f9a19dbe7414d7d2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f9a19dbe7414d7d2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f9a19dbe7414d7d2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f9a19dbe7414d7d2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f9a19dbe7414d7d2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f9a19dbe7414d7d2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f9a19dbe7414d7d2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f9a19dbe7414d7d2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f9a19dbe7414d7d2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f9a19dbe7414d7d2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f9a19dbe7414d7d2)]
    fn rust_f9a19dbe7414d7d2(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f9a19dbe7414d7d2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f9a19dbe7414d7d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F9A19DBE7414D7D2,
        GROUP_NAME,
        "count_rust_ts_mts_cts_f9a19dbe7414d7d2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f9a19dbe7414d7d2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f9a19dbe7414d7d2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f9a19dbe7414d7d2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f9a19dbe7414d7d2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f9a19dbe7414d7d2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f9a19dbe7414d7d2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f9a19dbe7414d7d2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f9a19dbe7414d7d2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f9a19dbe7414d7d2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f9a19dbe7414d7d2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f9a19dbe7414d7d2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f9a19dbe7414d7d2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f9a19dbe7414d7d2)]
    fn reference_f9a19dbe7414d7d2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f9a19dbe7414d7d2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_efb7d911af5c7887(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EFB7D911AF5C7887,
        GROUP_NAME,
        "count_javascript_charset_import_namespace_b_efb7d911af5c7887"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_efb7d911af5c7887)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_efb7d911af5c7887)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_efb7d911af5c7887)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_efb7d911af5c7887)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_efb7d911af5c7887)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_efb7d911af5c7887)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_efb7d911af5c7887)]
    #[bench::zero_run(args = (7usize), setup = setup_native_efb7d911af5c7887)]
    #[bench::space_run(args = (8usize), setup = setup_native_efb7d911af5c7887)]
    #[bench::newline_run(args = (9usize), setup = setup_native_efb7d911af5c7887)]
    #[bench::alternating(args = (10usize), setup = setup_native_efb7d911af5c7887)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_efb7d911af5c7887)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_efb7d911af5c7887)]
    fn native_efb7d911af5c7887(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_efb7d911af5c7887"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_efb7d911af5c7887(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EFB7D911AF5C7887,
        GROUP_NAME,
        "count_rust_charset_import_namespace_b_efb7d911af5c7887"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_efb7d911af5c7887)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_efb7d911af5c7887)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_efb7d911af5c7887)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_efb7d911af5c7887)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_efb7d911af5c7887)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_efb7d911af5c7887)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_efb7d911af5c7887)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_efb7d911af5c7887)]
    #[bench::space_run(args = (8usize), setup = setup_rust_efb7d911af5c7887)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_efb7d911af5c7887)]
    #[bench::alternating(args = (10usize), setup = setup_rust_efb7d911af5c7887)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_efb7d911af5c7887)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_efb7d911af5c7887)]
    fn rust_efb7d911af5c7887(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_efb7d911af5c7887"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_efb7d911af5c7887(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EFB7D911AF5C7887,
        GROUP_NAME,
        "count_rust_charset_import_namespace_b_efb7d911af5c7887"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_efb7d911af5c7887)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_efb7d911af5c7887)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_efb7d911af5c7887)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_efb7d911af5c7887)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_efb7d911af5c7887)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_efb7d911af5c7887)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_efb7d911af5c7887)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_efb7d911af5c7887)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_efb7d911af5c7887)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_efb7d911af5c7887)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_efb7d911af5c7887)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_efb7d911af5c7887)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_efb7d911af5c7887)]
    fn reference_efb7d911af5c7887(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_efb7d911af5c7887"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_757abb2fc0e3c6e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_757ABB2FC0E3C6E5,
        GROUP_NAME,
        "count_rust_js_mjs_cjs_jsx_757abb2fc0e3c6e5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_757abb2fc0e3c6e5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_757abb2fc0e3c6e5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_757abb2fc0e3c6e5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_757abb2fc0e3c6e5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_757abb2fc0e3c6e5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_757abb2fc0e3c6e5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_757abb2fc0e3c6e5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_757abb2fc0e3c6e5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_757abb2fc0e3c6e5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_757abb2fc0e3c6e5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_757abb2fc0e3c6e5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_757abb2fc0e3c6e5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_757abb2fc0e3c6e5)]
    fn rust_757abb2fc0e3c6e5(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_757abb2fc0e3c6e5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_757abb2fc0e3c6e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_757ABB2FC0E3C6E5,
        GROUP_NAME,
        "count_rust_js_mjs_cjs_jsx_757abb2fc0e3c6e5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_757abb2fc0e3c6e5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_757abb2fc0e3c6e5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_757abb2fc0e3c6e5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_757abb2fc0e3c6e5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_757abb2fc0e3c6e5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_757abb2fc0e3c6e5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_757abb2fc0e3c6e5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_757abb2fc0e3c6e5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_757abb2fc0e3c6e5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_757abb2fc0e3c6e5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_757abb2fc0e3c6e5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_757abb2fc0e3c6e5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_757abb2fc0e3c6e5)]
    fn reference_757abb2fc0e3c6e5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_757abb2fc0e3c6e5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4c1e0d116134764c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4C1E0D116134764C,
        GROUP_NAME,
        "count_javascript_charset_import_layer_namespa_4c1e0d116134764c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4c1e0d116134764c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4c1e0d116134764c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4c1e0d116134764c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4c1e0d116134764c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4c1e0d116134764c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4c1e0d116134764c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4c1e0d116134764c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4c1e0d116134764c)]
    #[bench::space_run(args = (8usize), setup = setup_native_4c1e0d116134764c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4c1e0d116134764c)]
    #[bench::alternating(args = (10usize), setup = setup_native_4c1e0d116134764c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4c1e0d116134764c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4c1e0d116134764c)]
    fn native_4c1e0d116134764c(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4c1e0d116134764c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4c1e0d116134764c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4C1E0D116134764C,
        GROUP_NAME,
        "count_rust_charset_import_layer_namespa_4c1e0d116134764c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4c1e0d116134764c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4c1e0d116134764c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4c1e0d116134764c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4c1e0d116134764c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4c1e0d116134764c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4c1e0d116134764c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4c1e0d116134764c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4c1e0d116134764c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4c1e0d116134764c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4c1e0d116134764c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4c1e0d116134764c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4c1e0d116134764c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4c1e0d116134764c)]
    fn rust_4c1e0d116134764c(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4c1e0d116134764c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4c1e0d116134764c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4C1E0D116134764C,
        GROUP_NAME,
        "count_rust_charset_import_layer_namespa_4c1e0d116134764c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4c1e0d116134764c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4c1e0d116134764c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4c1e0d116134764c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4c1e0d116134764c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4c1e0d116134764c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4c1e0d116134764c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4c1e0d116134764c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4c1e0d116134764c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4c1e0d116134764c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4c1e0d116134764c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4c1e0d116134764c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4c1e0d116134764c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4c1e0d116134764c)]
    fn reference_4c1e0d116134764c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4c1e0d116134764c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ac4e150352f7191b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AC4E150352F7191B,
        GROUP_NAME,
        "count_rust_html_vue_svelte_astro_ac4e150352f7191b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ac4e150352f7191b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ac4e150352f7191b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ac4e150352f7191b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ac4e150352f7191b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ac4e150352f7191b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ac4e150352f7191b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ac4e150352f7191b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ac4e150352f7191b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ac4e150352f7191b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ac4e150352f7191b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ac4e150352f7191b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ac4e150352f7191b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ac4e150352f7191b)]
    fn rust_ac4e150352f7191b(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ac4e150352f7191b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ac4e150352f7191b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AC4E150352F7191B,
        GROUP_NAME,
        "count_rust_html_vue_svelte_astro_ac4e150352f7191b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ac4e150352f7191b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ac4e150352f7191b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ac4e150352f7191b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ac4e150352f7191b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ac4e150352f7191b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ac4e150352f7191b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ac4e150352f7191b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ac4e150352f7191b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ac4e150352f7191b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ac4e150352f7191b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ac4e150352f7191b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ac4e150352f7191b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ac4e150352f7191b)]
    fn reference_ac4e150352f7191b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ac4e150352f7191b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cebf88813a3d9bf6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CEBF88813A3D9BF6,
        GROUP_NAME,
        "count_rust_js_mjs_cjs_jsx_cebf88813a3d9bf6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cebf88813a3d9bf6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cebf88813a3d9bf6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cebf88813a3d9bf6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cebf88813a3d9bf6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cebf88813a3d9bf6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cebf88813a3d9bf6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cebf88813a3d9bf6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cebf88813a3d9bf6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cebf88813a3d9bf6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cebf88813a3d9bf6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cebf88813a3d9bf6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cebf88813a3d9bf6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cebf88813a3d9bf6)]
    fn rust_cebf88813a3d9bf6(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cebf88813a3d9bf6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cebf88813a3d9bf6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CEBF88813A3D9BF6,
        GROUP_NAME,
        "count_rust_js_mjs_cjs_jsx_cebf88813a3d9bf6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cebf88813a3d9bf6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cebf88813a3d9bf6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cebf88813a3d9bf6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cebf88813a3d9bf6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cebf88813a3d9bf6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cebf88813a3d9bf6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cebf88813a3d9bf6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cebf88813a3d9bf6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cebf88813a3d9bf6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cebf88813a3d9bf6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cebf88813a3d9bf6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cebf88813a3d9bf6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cebf88813a3d9bf6)]
    fn reference_cebf88813a3d9bf6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cebf88813a3d9bf6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a6ec48ae78ce64e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A6EC48AE78CE64E1,
        GROUP_NAME,
        "count_rust_js_mjs_cjs_jsx_a6ec48ae78ce64e1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a6ec48ae78ce64e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a6ec48ae78ce64e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a6ec48ae78ce64e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a6ec48ae78ce64e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a6ec48ae78ce64e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a6ec48ae78ce64e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a6ec48ae78ce64e1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a6ec48ae78ce64e1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a6ec48ae78ce64e1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a6ec48ae78ce64e1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a6ec48ae78ce64e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a6ec48ae78ce64e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a6ec48ae78ce64e1)]
    fn rust_a6ec48ae78ce64e1(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a6ec48ae78ce64e1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a6ec48ae78ce64e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A6EC48AE78CE64E1,
        GROUP_NAME,
        "count_rust_js_mjs_cjs_jsx_a6ec48ae78ce64e1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a6ec48ae78ce64e1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a6ec48ae78ce64e1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a6ec48ae78ce64e1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a6ec48ae78ce64e1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a6ec48ae78ce64e1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a6ec48ae78ce64e1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a6ec48ae78ce64e1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a6ec48ae78ce64e1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a6ec48ae78ce64e1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a6ec48ae78ce64e1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a6ec48ae78ce64e1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a6ec48ae78ce64e1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a6ec48ae78ce64e1)]
    fn reference_a6ec48ae78ce64e1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a6ec48ae78ce64e1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ed8fc3df40c2ed26(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ED8FC3DF40C2ED26,
        GROUP_NAME,
        "count_rust_css_less_sass_scss_ed8fc3df40c2ed26"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ed8fc3df40c2ed26)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ed8fc3df40c2ed26)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ed8fc3df40c2ed26)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ed8fc3df40c2ed26)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ed8fc3df40c2ed26)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ed8fc3df40c2ed26)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ed8fc3df40c2ed26)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ed8fc3df40c2ed26)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ed8fc3df40c2ed26)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ed8fc3df40c2ed26)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ed8fc3df40c2ed26)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ed8fc3df40c2ed26)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ed8fc3df40c2ed26)]
    fn rust_ed8fc3df40c2ed26(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ed8fc3df40c2ed26"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ed8fc3df40c2ed26(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ED8FC3DF40C2ED26,
        GROUP_NAME,
        "count_rust_css_less_sass_scss_ed8fc3df40c2ed26"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ed8fc3df40c2ed26)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ed8fc3df40c2ed26)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ed8fc3df40c2ed26)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ed8fc3df40c2ed26)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ed8fc3df40c2ed26)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ed8fc3df40c2ed26)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ed8fc3df40c2ed26)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ed8fc3df40c2ed26)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ed8fc3df40c2ed26)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ed8fc3df40c2ed26)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ed8fc3df40c2ed26)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ed8fc3df40c2ed26)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ed8fc3df40c2ed26)]
    fn reference_ed8fc3df40c2ed26(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ed8fc3df40c2ed26"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_84a5ddf2b68dd70b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_84A5DDF2B68DD70B,
        GROUP_NAME,
        "count_rust_call_class_function_member_84a5ddf2b68dd70b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_84a5ddf2b68dd70b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_84a5ddf2b68dd70b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_84a5ddf2b68dd70b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_84a5ddf2b68dd70b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_84a5ddf2b68dd70b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_84a5ddf2b68dd70b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_84a5ddf2b68dd70b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_84a5ddf2b68dd70b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_84a5ddf2b68dd70b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_84a5ddf2b68dd70b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_84a5ddf2b68dd70b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_84a5ddf2b68dd70b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_84a5ddf2b68dd70b)]
    fn rust_84a5ddf2b68dd70b(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_84a5ddf2b68dd70b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_84a5ddf2b68dd70b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_84A5DDF2B68DD70B,
        GROUP_NAME,
        "count_rust_call_class_function_member_84a5ddf2b68dd70b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_84a5ddf2b68dd70b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_84a5ddf2b68dd70b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_84a5ddf2b68dd70b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_84a5ddf2b68dd70b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_84a5ddf2b68dd70b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_84a5ddf2b68dd70b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_84a5ddf2b68dd70b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_84a5ddf2b68dd70b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_84a5ddf2b68dd70b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_84a5ddf2b68dd70b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_84a5ddf2b68dd70b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_84a5ddf2b68dd70b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_84a5ddf2b68dd70b)]
    fn reference_84a5ddf2b68dd70b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_84a5ddf2b68dd70b"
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
                criterion::BenchmarkId::new(RUST_1F5B8D7D2E522BE0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1f5b8d7d2e522be0(regime);
                    bencher.iter(|| rust_1f5b8d7d2e522be0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1F5B8D7D2E522BE0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1f5b8d7d2e522be0(regime);
                    bencher.iter(|| reference_1f5b8d7d2e522be0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3CBCCECBCD8919AA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3cbccecbcd8919aa(regime);
                    bencher.iter(|| rust_3cbccecbcd8919aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3CBCCECBCD8919AA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3cbccecbcd8919aa(regime);
                    bencher.iter(|| reference_3cbccecbcd8919aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DAD1327522477142.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dad1327522477142(regime);
                    bencher.iter(|| rust_dad1327522477142(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DAD1327522477142.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dad1327522477142(regime);
                    bencher.iter(|| reference_dad1327522477142(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E0C10D92D3A899C8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e0c10d92d3a899c8(regime);
                    bencher.iter(|| rust_e0c10d92d3a899c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E0C10D92D3A899C8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e0c10d92d3a899c8(regime);
                    bencher.iter(|| reference_e0c10d92d3a899c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_64676BBB869B2FE8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_64676bbb869b2fe8(regime);
                    bencher.iter(|| rust_64676bbb869b2fe8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_64676BBB869B2FE8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_64676bbb869b2fe8(regime);
                    bencher.iter(|| reference_64676bbb869b2fe8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2FA6D55E92F67536.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2fa6d55e92f67536(regime);
                    bencher.iter(|| rust_2fa6d55e92f67536(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2FA6D55E92F67536.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2fa6d55e92f67536(regime);
                    bencher.iter(|| reference_2fa6d55e92f67536(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BE19F7C8BDFC9831.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_be19f7c8bdfc9831(regime);
                    bencher.iter(|| native_be19f7c8bdfc9831(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BE19F7C8BDFC9831.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_be19f7c8bdfc9831(regime);
                    bencher.iter(|| rust_be19f7c8bdfc9831(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BE19F7C8BDFC9831.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_be19f7c8bdfc9831(regime);
                    bencher.iter(|| reference_be19f7c8bdfc9831(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1B856ED20D28E990.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1b856ed20d28e990(regime);
                    bencher.iter(|| rust_1b856ed20d28e990(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1B856ED20D28E990.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1b856ed20d28e990(regime);
                    bencher.iter(|| reference_1b856ed20d28e990(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D1C2562506396A6F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d1c2562506396a6f(regime);
                    bencher.iter(|| rust_d1c2562506396a6f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D1C2562506396A6F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d1c2562506396a6f(regime);
                    bencher.iter(|| reference_d1c2562506396a6f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1144268E2ECC5BC8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1144268e2ecc5bc8(regime);
                    bencher.iter(|| rust_1144268e2ecc5bc8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1144268E2ECC5BC8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1144268e2ecc5bc8(regime);
                    bencher.iter(|| reference_1144268e2ecc5bc8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BDF0958D8CFEF0DE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bdf0958d8cfef0de(regime);
                    bencher.iter(|| rust_bdf0958d8cfef0de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BDF0958D8CFEF0DE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bdf0958d8cfef0de(regime);
                    bencher.iter(|| reference_bdf0958d8cfef0de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_37F05AD19F4019ED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_37f05ad19f4019ed(regime);
                    bencher.iter(|| rust_37f05ad19f4019ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_37F05AD19F4019ED.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_37f05ad19f4019ed(regime);
                    bencher.iter(|| reference_37f05ad19f4019ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FDBD38F73F22069E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fdbd38f73f22069e(regime);
                    bencher.iter(|| rust_fdbd38f73f22069e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FDBD38F73F22069E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fdbd38f73f22069e(regime);
                    bencher.iter(|| reference_fdbd38f73f22069e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4424A46230AF71FA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4424a46230af71fa(regime);
                    bencher.iter(|| rust_4424a46230af71fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4424A46230AF71FA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4424a46230af71fa(regime);
                    bencher.iter(|| reference_4424a46230af71fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_52FE1C3F30BE3DCD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_52fe1c3f30be3dcd(regime);
                    bencher.iter(|| rust_52fe1c3f30be3dcd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_52FE1C3F30BE3DCD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_52fe1c3f30be3dcd(regime);
                    bencher.iter(|| reference_52fe1c3f30be3dcd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_106122692A91C927.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_106122692a91c927(regime);
                    bencher.iter(|| rust_106122692a91c927(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_106122692A91C927.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_106122692a91c927(regime);
                    bencher.iter(|| reference_106122692a91c927(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_14BE3DB1115FFDBF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_14be3db1115ffdbf(regime);
                    bencher.iter(|| rust_14be3db1115ffdbf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_14BE3DB1115FFDBF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_14be3db1115ffdbf(regime);
                    bencher.iter(|| reference_14be3db1115ffdbf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EC38D7186A1AA177.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ec38d7186a1aa177(regime);
                    bencher.iter(|| rust_ec38d7186a1aa177(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EC38D7186A1AA177.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ec38d7186a1aa177(regime);
                    bencher.iter(|| reference_ec38d7186a1aa177(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FB8EC9E6EE5EC53A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fb8ec9e6ee5ec53a(regime);
                    bencher.iter(|| rust_fb8ec9e6ee5ec53a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FB8EC9E6EE5EC53A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fb8ec9e6ee5ec53a(regime);
                    bencher.iter(|| reference_fb8ec9e6ee5ec53a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4E5D965648D3B17A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4e5d965648d3b17a(regime);
                    bencher.iter(|| native_4e5d965648d3b17a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4E5D965648D3B17A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4e5d965648d3b17a(regime);
                    bencher.iter(|| rust_4e5d965648d3b17a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4E5D965648D3B17A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4e5d965648d3b17a(regime);
                    bencher.iter(|| reference_4e5d965648d3b17a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_62FF2E710F8B4464.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_62ff2e710f8b4464(regime);
                    bencher.iter(|| rust_62ff2e710f8b4464(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_62FF2E710F8B4464.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_62ff2e710f8b4464(regime);
                    bencher.iter(|| reference_62ff2e710f8b4464(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1B1D47C2B5E02843.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1b1d47c2b5e02843(regime);
                    bencher.iter(|| rust_1b1d47c2b5e02843(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1B1D47C2B5E02843.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1b1d47c2b5e02843(regime);
                    bencher.iter(|| reference_1b1d47c2b5e02843(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E6471C32D0B4F354.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e6471c32d0b4f354(regime);
                    bencher.iter(|| rust_e6471c32d0b4f354(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E6471C32D0B4F354.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e6471c32d0b4f354(regime);
                    bencher.iter(|| reference_e6471c32d0b4f354(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F9A19DBE7414D7D2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f9a19dbe7414d7d2(regime);
                    bencher.iter(|| rust_f9a19dbe7414d7d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F9A19DBE7414D7D2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f9a19dbe7414d7d2(regime);
                    bencher.iter(|| reference_f9a19dbe7414d7d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EFB7D911AF5C7887.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_efb7d911af5c7887(regime);
                    bencher.iter(|| native_efb7d911af5c7887(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EFB7D911AF5C7887.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_efb7d911af5c7887(regime);
                    bencher.iter(|| rust_efb7d911af5c7887(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EFB7D911AF5C7887.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_efb7d911af5c7887(regime);
                    bencher.iter(|| reference_efb7d911af5c7887(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_757ABB2FC0E3C6E5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_757abb2fc0e3c6e5(regime);
                    bencher.iter(|| rust_757abb2fc0e3c6e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_757ABB2FC0E3C6E5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_757abb2fc0e3c6e5(regime);
                    bencher.iter(|| reference_757abb2fc0e3c6e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4C1E0D116134764C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4c1e0d116134764c(regime);
                    bencher.iter(|| native_4c1e0d116134764c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4C1E0D116134764C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4c1e0d116134764c(regime);
                    bencher.iter(|| rust_4c1e0d116134764c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4C1E0D116134764C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4c1e0d116134764c(regime);
                    bencher.iter(|| reference_4c1e0d116134764c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AC4E150352F7191B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ac4e150352f7191b(regime);
                    bencher.iter(|| rust_ac4e150352f7191b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AC4E150352F7191B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ac4e150352f7191b(regime);
                    bencher.iter(|| reference_ac4e150352f7191b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CEBF88813A3D9BF6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cebf88813a3d9bf6(regime);
                    bencher.iter(|| rust_cebf88813a3d9bf6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CEBF88813A3D9BF6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cebf88813a3d9bf6(regime);
                    bencher.iter(|| reference_cebf88813a3d9bf6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A6EC48AE78CE64E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a6ec48ae78ce64e1(regime);
                    bencher.iter(|| rust_a6ec48ae78ce64e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A6EC48AE78CE64E1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a6ec48ae78ce64e1(regime);
                    bencher.iter(|| reference_a6ec48ae78ce64e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ED8FC3DF40C2ED26.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ed8fc3df40c2ed26(regime);
                    bencher.iter(|| rust_ed8fc3df40c2ed26(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ED8FC3DF40C2ED26.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ed8fc3df40c2ed26(regime);
                    bencher.iter(|| reference_ed8fc3df40c2ed26(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_84A5DDF2B68DD70B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_84a5ddf2b68dd70b(regime);
                    bencher.iter(|| rust_84a5ddf2b68dd70b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_84A5DDF2B68DD70B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_84a5ddf2b68dd70b(regime);
                    bencher.iter(|| reference_84a5ddf2b68dd70b(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_1F5B8D7D2E522BE0 , REFERENCE_1F5B8D7D2E522BE0 , RUST_3CBCCECBCD8919AA , REFERENCE_3CBCCECBCD8919AA , RUST_DAD1327522477142 , REFERENCE_DAD1327522477142 , RUST_E0C10D92D3A899C8 , REFERENCE_E0C10D92D3A899C8 , RUST_64676BBB869B2FE8 , REFERENCE_64676BBB869B2FE8 , RUST_2FA6D55E92F67536 , REFERENCE_2FA6D55E92F67536 , NATIVE_BE19F7C8BDFC9831 , RUST_BE19F7C8BDFC9831 , REFERENCE_BE19F7C8BDFC9831 , RUST_1B856ED20D28E990 , REFERENCE_1B856ED20D28E990 , RUST_D1C2562506396A6F , REFERENCE_D1C2562506396A6F , RUST_1144268E2ECC5BC8 , REFERENCE_1144268E2ECC5BC8 , RUST_BDF0958D8CFEF0DE , REFERENCE_BDF0958D8CFEF0DE , RUST_37F05AD19F4019ED , REFERENCE_37F05AD19F4019ED , RUST_FDBD38F73F22069E , REFERENCE_FDBD38F73F22069E , RUST_4424A46230AF71FA , REFERENCE_4424A46230AF71FA , RUST_52FE1C3F30BE3DCD , REFERENCE_52FE1C3F30BE3DCD , RUST_106122692A91C927 , REFERENCE_106122692A91C927 , RUST_14BE3DB1115FFDBF , REFERENCE_14BE3DB1115FFDBF , RUST_EC38D7186A1AA177 , REFERENCE_EC38D7186A1AA177 , RUST_FB8EC9E6EE5EC53A , REFERENCE_FB8EC9E6EE5EC53A , NATIVE_4E5D965648D3B17A , RUST_4E5D965648D3B17A , REFERENCE_4E5D965648D3B17A , RUST_62FF2E710F8B4464 , REFERENCE_62FF2E710F8B4464 , RUST_1B1D47C2B5E02843 , REFERENCE_1B1D47C2B5E02843 , RUST_E6471C32D0B4F354 , REFERENCE_E6471C32D0B4F354 , RUST_F9A19DBE7414D7D2 , REFERENCE_F9A19DBE7414D7D2 , NATIVE_EFB7D911AF5C7887 , RUST_EFB7D911AF5C7887 , REFERENCE_EFB7D911AF5C7887 , RUST_757ABB2FC0E3C6E5 , REFERENCE_757ABB2FC0E3C6E5 , NATIVE_4C1E0D116134764C , RUST_4C1E0D116134764C , REFERENCE_4C1E0D116134764C , RUST_AC4E150352F7191B , REFERENCE_AC4E150352F7191B , RUST_CEBF88813A3D9BF6 , REFERENCE_CEBF88813A3D9BF6 , RUST_A6EC48AE78CE64E1 , REFERENCE_A6EC48AE78CE64E1 , RUST_ED8FC3DF40C2ED26 , REFERENCE_ED8FC3DF40C2ED26 , RUST_84A5DDF2B68DD70B , REFERENCE_84A5DDF2B68DD70B] , } , } ,);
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
