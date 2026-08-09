//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_alternation_unicode_001";
regexity::regex!(
    Native0,
    "@import\\s+(?:url\\()?('[^']+\\.css'|\"[^\"]+\\.css\"|[^'\"\\s)]+\\.css)",
    dialect = JavaScript
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "@import\\s+(?:url\\()?('[^']+\\.css'|\"[^\"]+\\.css\"|[^'\"\\s)]+\\.css)",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "\\\\[0-9a-fA-F]{1,6}(\\r\\n|\\s)?",
    dialect = JavaScript
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "\\\\[0-9a-fA-F]{1,6}(\\r\\n|\\s)?", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "(?:\\{<S>*\\.{3}(?:[^{}]|<BRACES>)*\\})",
    dialect = JavaScript
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "(?:\\{<S>*\\.{3}(?:[^{}]|<BRACES>)*\\})",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "<link\\s[^>]*rel=\"(?:preload|modulepreload|stylesheet|preconnect|dns-prefetch)\"[^>]*>",
    dialect = JavaScript
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "<link\\s[^>]*rel=\"(?:preload|modulepreload|stylesheet|preconnect|dns-prefetch)\"[^>]*>",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "\\/(?:(ld-linux-|[^/]+-linux-gnu\\/)|(libc.musl-|ld-musl-))",
    dialect = JavaScript
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "\\/(?:(ld-linux-|[^/]+-linux-gnu\\/)|(libc.musl-|ld-musl-))",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "(?:const|var)\\s+\\S+\\s*=\\s*\\(?function\\([^()]*\\)\\s*\\{\\s*\"use strict\";",
    dialect = JavaScript
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "(?:const|var)\\s+\\S+\\s*=\\s*\\(?function\\([^()]*\\)\\s*\\{\\s*\"use strict\";",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "(?:import|export)\\s.*?\\sfrom\\s+[\"']([^\"']+)[\"']",
    dialect = JavaScript
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "(?:import|export)\\s.*?\\sfrom\\s+[\"']([^\"']+)[\"']",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "(?:╭─|,-)\\[(\\d+):(\\d+)\\]",
    dialect = JavaScript
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "(?:╭─|,-)\\[(\\d+):(\\d+)\\]", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "(\\d+\\/\\d+)|(\\d+\\.?\\d+)",
    dialect = JavaScript
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "(\\d+\\/\\d+)|(\\d+\\.?\\d+)", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "(\"(?:[^\"\\\\]|\\\\.)*\")|(\\/(?:[^/\\\\]|\\\\.)*\\/)|(\\[[^\\]]*\\])",
    dialect = JavaScript
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "(\"(?:[^\"\\\\]|\\\\.)*\")|(\\/(?:[^/\\\\]|\\\\.)*\\/)|(\\[[^\\]]*\\])",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "(<)!--\\s*|\\s*--(>)", dialect = JavaScript);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "(<)!--\\s*|\\s*--(>)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "[a-z][A-Z]|[A-Z]{2}[a-z]|[0-9][a-zA-Z]|[a-zA-Z][0-9]|[^a-zA-Z0-9 ]",
    dialect = JavaScript
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "[a-z][A-Z]|[A-Z]{2}[a-z]|[0-9][a-zA-Z]|[a-zA-Z][0-9]|[^a-zA-Z0-9 ]",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "\\.(\\w+)|\\[(\\d+)\\]|\\[\"([^\"]+)\"\\]|\\['([^']+)'\\]",
    dialect = JavaScript
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "\\.(\\w+)|\\[(\\d+)\\]|\\[\"([^\"]+)\"\\]|\\['([^']+)'\\]",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "\\/\\*([\\s\\S]*?)\\*\\/|\\/\\/.*",
    dialect = JavaScript
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "\\/\\*([\\s\\S]*?)\\*\\/|\\/\\/.*", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "(?:\"([^\"]*)\"|'([^'])*'|([^>\\s]+))",
    dialect = JavaScript
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "(?:\"([^\"]*)\"|'([^'])*'|([^>\\s]+))",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "\\\\(.)|([\"'])", dialect = JavaScript);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "\\\\(.)|([\"'])", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "\\\\(\\$\\{|\\r\\n?|\\n|.)|[\"'`]|\\$\\{|(\\r\\n?|\\n)",
    dialect = JavaScript
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "\\\\(\\$\\{|\\r\\n?|\\n|.)|[\"'`]|\\$\\{|(\\r\\n?|\\n)",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "\"[^\"]+\"|'[^']+'", dialect = JavaScript);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "\"[^\"]+\"|'[^']+'", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "\\\\u[0-9a-f]{4}|\\\\x[0-9a-f]{2}|\\\\[^ux]",
    dialect = JavaScript
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "\\\\u[0-9a-f]{4}|\\\\x[0-9a-f]{2}|\\\\[^ux]",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "\\/\\/.*|\\/\\*[\\s\\S]*?\\*\\/",
    dialect = JavaScript
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "\\/\\/.*|\\/\\*[\\s\\S]*?\\*\\/", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "\"[^\"']*'[^\"]*\"|'[^'\"]*\"[^']*'",
    dialect = JavaScript
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "\"[^\"']*'[^\"]*\"|'[^'\"]*\"[^']*'",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "'(?:[^'\\\\]|\\\\.)*'|\"(?:[^\"\\\\]|\\\\.)*\"|`(?:[^`\\\\]|\\\\.)*\\$\\{|\\}(?:[^`\\\\]|\\\\.)*`|`(?:[^`\\\\]|\\\\.)*`",
    dialect = JavaScript
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "'(?:[^'\\\\]|\\\\.)*'|\"(?:[^\"\\\\]|\\\\.)*\"|`(?:[^`\\\\]|\\\\.)*\\$\\{|\\}(?:[^`\\\\]|\\\\.)*`|`(?:[^`\\\\]|\\\\.)*`",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "\\r\\n?|\\n|\\u2028|\\u2029",
    dialect = JavaScript
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "\\r\\n?|\\n|\\u2028|\\u2029", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "\\\\[\\s\\S]|\\.", dialect = JavaScript);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "\\\\[\\s\\S]|\\.", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "@namespace|@[\\w-]*\\\\", dialect = JavaScript);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "@namespace|@[\\w-]*\\\\", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "<|&#?\\w+;", dialect = JavaScript);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "<|&#?\\w+;", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "\\r\\n|[\\r\\n\\u2028\\u2029]",
    dialect = JavaScript
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "\\r\\n|[\\r\\n\\u2028\\u2029]", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
static ENTRIES: [support::Entry; 27usize] = [
    support::Entry {
        local: 0usize,
        index: 4568usize,
        id: "1a833b8fc03dbc15",
        pattern: "@import\\s+(?:url\\()?('[^']+\\.css'|\"[^\"]+\\.css\"|[^'\"\\s)]+\\.css)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/css.ts",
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
        index: 7512usize,
        id: "df3360e6f73a7b69",
        pattern: "\\\\[0-9a-fA-F]{1,6}(\\r\\n|\\s)?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/phases/1-parse/read/style.js",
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
        index: 1027usize,
        id: "231ee12ed8a6e6d7",
        pattern: "(?:\\{<S>*\\.{3}(?:[^{}]|<BRACES>)*\\})",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro-prism/src/plugin.ts",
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
        index: 4417usize,
        id: "619ebd7115e72e70",
        pattern: "<link\\s[^>]*rel=\"(?:preload|modulepreload|stylesheet|preconnect|dns-prefetch)\"[^>]*>",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/integrations/react/src/server.ts",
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
        index: 6800usize,
        id: "0eea76392e2c9382",
        pattern: "\\/(?:(ld-linux-|[^/]+-linux-gnu\\/)|(libc.musl-|ld-musl-))",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-core/sources/nodeUtils.ts",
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
        index: 1089usize,
        id: "c15813e7aed31aeb",
        pattern: "(?:const|var)\\s+\\S+\\s*=\\s*\\(?function\\([^()]*\\)\\s*\\{\\s*\"use strict\";",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/esbuild.ts",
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
        index: 1101usize,
        id: "5a38a6d5cb9fabd0",
        pattern: "(?:import|export)\\s.*?\\sfrom\\s+[\"']([^\"']+)[\"']",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/TypeScript/blob/5739027c9a7df24e27123f453a50c011b37717b6/Herebyfile.mjs",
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
        index: 1122usize,
        id: "c422e702e63253a8",
        pattern: "(?:╭─|,-)\\[(\\d+):(\\d+)\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/parcel-bundler/parcel/blob/59484858a1a0bcbb71f74088956bb437a2db6505/packages/optimizers/swc/src/SwcOptimizer.js",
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
        index: 2768usize,
        id: "1da7180e8e651975",
        pattern: "(\\d+\\/\\d+)|(\\d+\\.?\\d+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/tailwindcss/src/canonicalize-candidates.ts",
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
        index: 502usize,
        id: "7a7f4fc715db6768",
        pattern: "(\"(?:[^\"\\\\]|\\\\.)*\")|(\\/(?:[^/\\\\]|\\\\.)*\\/)|(\\[[^\\]]*\\])",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/trace-viewer/src/ui/ariaModeView.tsx",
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
        index: 770usize,
        id: "cbc9cde03295113a",
        pattern: "(<)!--\\s*|\\s*--(>)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/lodash/lodash/blob/a666ba591064c8011988275790ad7d625279f09c/lib/main/build-site.js",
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
        index: 6200usize,
        id: "a081962b9f43cf53",
        pattern: "[a-z][A-Z]|[A-Z]{2}[a-z]|[0-9][a-zA-Z]|[a-zA-Z][0-9]|[^a-zA-Z0-9 ]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/lodash/lodash/blob/a666ba591064c8011988275790ad7d625279f09c/lodash.js",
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
        index: 6633usize,
        id: "4e0cac911dcb8607",
        pattern: "\\.(\\w+)|\\[(\\d+)\\]|\\[\"([^\"]+)\"\\]|\\['([^']+)'\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/markdown/satteri/src/satteri-processor.ts",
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
        index: 6850usize,
        id: "b7acf750869db5f1",
        pattern: "\\/\\*([\\s\\S]*?)\\*\\/|\\/\\/.*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/packages/compiler-sfc/src/style/cssVars.ts",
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
        index: 839usize,
        id: "62f2681ce2e377eb",
        pattern: "(?:\"([^\"]*)\"|'([^'])*'|([^>\\s]+))",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/phases/1-parse/state/element.js",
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
        index: 7467usize,
        id: "02c16e0ce4f809e6",
        pattern: "\\\\(.)|([\"'])",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/utilities/public.js",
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
        index: 7492usize,
        id: "4e1b9a1f8f365c86",
        pattern: "\\\\(\\$\\{|\\r\\n?|\\n|.)|[\"'`]|\\$\\{|(\\r\\n?|\\n)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/quotes.js",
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
        index: 284usize,
        id: "909447b17f88e92a",
        pattern: "\"[^\"]+\"|'[^']+'",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-css/parse/parse-selector.js",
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
        index: 7546usize,
        id: "b1ae31b5c4cac1d1",
        pattern: "\\\\u[0-9a-f]{4}|\\\\x[0-9a-f]{2}|\\\\[^ux]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/manual/resources/prettify.js",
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
        index: 6873usize,
        id: "1986fa3424cf9db8",
        pattern: "\\/\\/.*|\\/\\*[\\s\\S]*?\\*\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/integrations/vue/src/editor.cts",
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
        index: 280usize,
        id: "2ba69499fa6e88f1",
        pattern: "\"[^\"']*'[^\"]*\"|'[^'\"]*\"[^']*'",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/asset.ts",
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
        index: 465usize,
        id: "8aea9e1a84cdbc0a",
        pattern: "'(?:[^'\\\\]|\\\\.)*'|\"(?:[^\"\\\\]|\\\\.)*\"|`(?:[^`\\\\]|\\\\.)*\\$\\{|\\}(?:[^`\\\\]|\\\\.)*`|`(?:[^`\\\\]|\\\\.)*`",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/packages/compiler-core/src/validateExpression.ts",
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
        index: 8137usize,
        id: "50c6d6f587f11475",
        pattern: "\\r\\n?|\\n|\\u2028|\\u2029",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/javascript/syntax.js",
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
        index: 7518usize,
        id: "3e64b97cbbbfdce1",
        pattern: "\\\\[\\s\\S]|\\.",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/util/globUtils.js",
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
        index: 4572usize,
        id: "d23d25f2d19510e6",
        pattern: "@namespace|@[\\w-]*\\\\",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/syntax.js",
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
        index: 4484usize,
        id: "985543bc8c648e8c",
        pattern: "<|&#?\\w+;",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jquery/jquery/blob/71c0dd14927c41d1aab5ce5ef2687d7808a4186b/src/manipulation/buildFragment.js",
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
        index: 8141usize,
        id: "8d541149f98fbe6a",
        pattern: "\\r\\n|[\\r\\n\\u2028\\u2029]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/shared/ast-utils.js",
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
];
mod measurements {
    use super::*;
    fn setup_native_1a833b8fc03dbc15(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1A833B8FC03DBC15,
        GROUP_NAME,
        "count_javascript_import_s_url_css_1a833b8fc03dbc15"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1a833b8fc03dbc15)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1a833b8fc03dbc15)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1a833b8fc03dbc15)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1a833b8fc03dbc15)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1a833b8fc03dbc15)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1a833b8fc03dbc15)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1a833b8fc03dbc15)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1a833b8fc03dbc15)]
    #[bench::space_run(args = (8usize), setup = setup_native_1a833b8fc03dbc15)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1a833b8fc03dbc15)]
    #[bench::alternating(args = (10usize), setup = setup_native_1a833b8fc03dbc15)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1a833b8fc03dbc15)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1a833b8fc03dbc15)]
    fn native_1a833b8fc03dbc15(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1a833b8fc03dbc15"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1a833b8fc03dbc15(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1A833B8FC03DBC15,
        GROUP_NAME,
        "count_rust_import_s_url_css_1a833b8fc03dbc15"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1a833b8fc03dbc15)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1a833b8fc03dbc15)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1a833b8fc03dbc15)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1a833b8fc03dbc15)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1a833b8fc03dbc15)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1a833b8fc03dbc15)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1a833b8fc03dbc15)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1a833b8fc03dbc15)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1a833b8fc03dbc15)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1a833b8fc03dbc15)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1a833b8fc03dbc15)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1a833b8fc03dbc15)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1a833b8fc03dbc15)]
    fn rust_1a833b8fc03dbc15(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1a833b8fc03dbc15"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1a833b8fc03dbc15(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1A833B8FC03DBC15,
        GROUP_NAME,
        "count_rust_import_s_url_css_1a833b8fc03dbc15"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1a833b8fc03dbc15)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1a833b8fc03dbc15)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1a833b8fc03dbc15)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1a833b8fc03dbc15)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1a833b8fc03dbc15)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1a833b8fc03dbc15)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1a833b8fc03dbc15)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1a833b8fc03dbc15)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1a833b8fc03dbc15)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1a833b8fc03dbc15)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1a833b8fc03dbc15)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1a833b8fc03dbc15)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1a833b8fc03dbc15)]
    fn reference_1a833b8fc03dbc15(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1a833b8fc03dbc15"
        );
        std::hint::black_box(result)
    }
    fn setup_native_df3360e6f73a7b69(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DF3360E6F73A7B69,
        GROUP_NAME,
        "count_javascript_0_9a_fa_f_df3360e6f73a7b69"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_df3360e6f73a7b69)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_df3360e6f73a7b69)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_df3360e6f73a7b69)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_df3360e6f73a7b69)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_df3360e6f73a7b69)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_df3360e6f73a7b69)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_df3360e6f73a7b69)]
    #[bench::zero_run(args = (7usize), setup = setup_native_df3360e6f73a7b69)]
    #[bench::space_run(args = (8usize), setup = setup_native_df3360e6f73a7b69)]
    #[bench::newline_run(args = (9usize), setup = setup_native_df3360e6f73a7b69)]
    #[bench::alternating(args = (10usize), setup = setup_native_df3360e6f73a7b69)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_df3360e6f73a7b69)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_df3360e6f73a7b69)]
    fn native_df3360e6f73a7b69(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_df3360e6f73a7b69"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_df3360e6f73a7b69(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DF3360E6F73A7B69,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_df3360e6f73a7b69"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_df3360e6f73a7b69)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_df3360e6f73a7b69)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_df3360e6f73a7b69)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_df3360e6f73a7b69)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_df3360e6f73a7b69)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_df3360e6f73a7b69)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_df3360e6f73a7b69)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_df3360e6f73a7b69)]
    #[bench::space_run(args = (8usize), setup = setup_rust_df3360e6f73a7b69)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_df3360e6f73a7b69)]
    #[bench::alternating(args = (10usize), setup = setup_rust_df3360e6f73a7b69)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_df3360e6f73a7b69)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_df3360e6f73a7b69)]
    fn rust_df3360e6f73a7b69(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_df3360e6f73a7b69"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_df3360e6f73a7b69(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DF3360E6F73A7B69,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_df3360e6f73a7b69"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_df3360e6f73a7b69)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_df3360e6f73a7b69)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_df3360e6f73a7b69)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_df3360e6f73a7b69)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_df3360e6f73a7b69)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_df3360e6f73a7b69)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_df3360e6f73a7b69)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_df3360e6f73a7b69)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_df3360e6f73a7b69)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_df3360e6f73a7b69)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_df3360e6f73a7b69)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_df3360e6f73a7b69)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_df3360e6f73a7b69)]
    fn reference_df3360e6f73a7b69(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_df3360e6f73a7b69"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_231ee12ed8a6e6d7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_231EE12ED8A6E6D7,
        GROUP_NAME,
        "count_rust_s_3_braces_231ee12ed8a6e6d7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_231ee12ed8a6e6d7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_231ee12ed8a6e6d7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_231ee12ed8a6e6d7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_231ee12ed8a6e6d7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_231ee12ed8a6e6d7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_231ee12ed8a6e6d7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_231ee12ed8a6e6d7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_231ee12ed8a6e6d7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_231ee12ed8a6e6d7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_231ee12ed8a6e6d7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_231ee12ed8a6e6d7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_231ee12ed8a6e6d7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_231ee12ed8a6e6d7)]
    fn rust_231ee12ed8a6e6d7(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_231ee12ed8a6e6d7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_231ee12ed8a6e6d7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_231EE12ED8A6E6D7,
        GROUP_NAME,
        "count_rust_s_3_braces_231ee12ed8a6e6d7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_231ee12ed8a6e6d7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_231ee12ed8a6e6d7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_231ee12ed8a6e6d7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_231ee12ed8a6e6d7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_231ee12ed8a6e6d7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_231ee12ed8a6e6d7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_231ee12ed8a6e6d7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_231ee12ed8a6e6d7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_231ee12ed8a6e6d7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_231ee12ed8a6e6d7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_231ee12ed8a6e6d7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_231ee12ed8a6e6d7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_231ee12ed8a6e6d7)]
    fn reference_231ee12ed8a6e6d7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_231ee12ed8a6e6d7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_619ebd7115e72e70(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_619EBD7115E72E70,
        GROUP_NAME,
        "count_javascript_link_s_rel_preload_619ebd7115e72e70"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_619ebd7115e72e70)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_619ebd7115e72e70)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_619ebd7115e72e70)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_619ebd7115e72e70)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_619ebd7115e72e70)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_619ebd7115e72e70)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_619ebd7115e72e70)]
    #[bench::zero_run(args = (7usize), setup = setup_native_619ebd7115e72e70)]
    #[bench::space_run(args = (8usize), setup = setup_native_619ebd7115e72e70)]
    #[bench::newline_run(args = (9usize), setup = setup_native_619ebd7115e72e70)]
    #[bench::alternating(args = (10usize), setup = setup_native_619ebd7115e72e70)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_619ebd7115e72e70)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_619ebd7115e72e70)]
    fn native_619ebd7115e72e70(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_619ebd7115e72e70"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_619ebd7115e72e70(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_619EBD7115E72E70,
        GROUP_NAME,
        "count_rust_link_s_rel_preload_619ebd7115e72e70"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_619ebd7115e72e70)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_619ebd7115e72e70)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_619ebd7115e72e70)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_619ebd7115e72e70)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_619ebd7115e72e70)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_619ebd7115e72e70)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_619ebd7115e72e70)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_619ebd7115e72e70)]
    #[bench::space_run(args = (8usize), setup = setup_rust_619ebd7115e72e70)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_619ebd7115e72e70)]
    #[bench::alternating(args = (10usize), setup = setup_rust_619ebd7115e72e70)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_619ebd7115e72e70)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_619ebd7115e72e70)]
    fn rust_619ebd7115e72e70(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_619ebd7115e72e70"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_619ebd7115e72e70(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_619EBD7115E72E70,
        GROUP_NAME,
        "count_rust_link_s_rel_preload_619ebd7115e72e70"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_619ebd7115e72e70)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_619ebd7115e72e70)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_619ebd7115e72e70)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_619ebd7115e72e70)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_619ebd7115e72e70)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_619ebd7115e72e70)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_619ebd7115e72e70)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_619ebd7115e72e70)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_619ebd7115e72e70)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_619ebd7115e72e70)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_619ebd7115e72e70)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_619ebd7115e72e70)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_619ebd7115e72e70)]
    fn reference_619ebd7115e72e70(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_619ebd7115e72e70"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0eea76392e2c9382(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0EEA76392E2C9382,
        GROUP_NAME,
        "count_javascript_ld_linux_linux_gnu_0eea76392e2c9382"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0eea76392e2c9382)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0eea76392e2c9382)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0eea76392e2c9382)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0eea76392e2c9382)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0eea76392e2c9382)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0eea76392e2c9382)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0eea76392e2c9382)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0eea76392e2c9382)]
    #[bench::space_run(args = (8usize), setup = setup_native_0eea76392e2c9382)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0eea76392e2c9382)]
    #[bench::alternating(args = (10usize), setup = setup_native_0eea76392e2c9382)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0eea76392e2c9382)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0eea76392e2c9382)]
    fn native_0eea76392e2c9382(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0eea76392e2c9382"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0eea76392e2c9382(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0EEA76392E2C9382,
        GROUP_NAME,
        "count_rust_ld_linux_linux_gnu_0eea76392e2c9382"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0eea76392e2c9382)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0eea76392e2c9382)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0eea76392e2c9382)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0eea76392e2c9382)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0eea76392e2c9382)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0eea76392e2c9382)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0eea76392e2c9382)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0eea76392e2c9382)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0eea76392e2c9382)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0eea76392e2c9382)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0eea76392e2c9382)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0eea76392e2c9382)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0eea76392e2c9382)]
    fn rust_0eea76392e2c9382(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0eea76392e2c9382"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0eea76392e2c9382(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0EEA76392E2C9382,
        GROUP_NAME,
        "count_rust_ld_linux_linux_gnu_0eea76392e2c9382"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0eea76392e2c9382)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0eea76392e2c9382)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0eea76392e2c9382)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0eea76392e2c9382)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0eea76392e2c9382)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0eea76392e2c9382)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0eea76392e2c9382)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0eea76392e2c9382)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0eea76392e2c9382)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0eea76392e2c9382)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0eea76392e2c9382)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0eea76392e2c9382)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0eea76392e2c9382)]
    fn reference_0eea76392e2c9382(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0eea76392e2c9382"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c15813e7aed31aeb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C15813E7AED31AEB,
        GROUP_NAME,
        "count_javascript_const_var_s_s_c15813e7aed31aeb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c15813e7aed31aeb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c15813e7aed31aeb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c15813e7aed31aeb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c15813e7aed31aeb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c15813e7aed31aeb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c15813e7aed31aeb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c15813e7aed31aeb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c15813e7aed31aeb)]
    #[bench::space_run(args = (8usize), setup = setup_native_c15813e7aed31aeb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c15813e7aed31aeb)]
    #[bench::alternating(args = (10usize), setup = setup_native_c15813e7aed31aeb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c15813e7aed31aeb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c15813e7aed31aeb)]
    fn native_c15813e7aed31aeb(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c15813e7aed31aeb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c15813e7aed31aeb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C15813E7AED31AEB,
        GROUP_NAME,
        "count_rust_const_var_s_s_c15813e7aed31aeb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c15813e7aed31aeb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c15813e7aed31aeb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c15813e7aed31aeb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c15813e7aed31aeb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c15813e7aed31aeb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c15813e7aed31aeb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c15813e7aed31aeb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c15813e7aed31aeb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c15813e7aed31aeb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c15813e7aed31aeb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c15813e7aed31aeb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c15813e7aed31aeb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c15813e7aed31aeb)]
    fn rust_c15813e7aed31aeb(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c15813e7aed31aeb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c15813e7aed31aeb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C15813E7AED31AEB,
        GROUP_NAME,
        "count_rust_const_var_s_s_c15813e7aed31aeb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c15813e7aed31aeb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c15813e7aed31aeb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c15813e7aed31aeb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c15813e7aed31aeb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c15813e7aed31aeb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c15813e7aed31aeb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c15813e7aed31aeb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c15813e7aed31aeb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c15813e7aed31aeb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c15813e7aed31aeb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c15813e7aed31aeb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c15813e7aed31aeb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c15813e7aed31aeb)]
    fn reference_c15813e7aed31aeb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c15813e7aed31aeb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5a38a6d5cb9fabd0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5A38A6D5CB9FABD0,
        GROUP_NAME,
        "count_javascript_import_export_s_sfrom_5a38a6d5cb9fabd0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5a38a6d5cb9fabd0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5a38a6d5cb9fabd0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5a38a6d5cb9fabd0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5a38a6d5cb9fabd0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5a38a6d5cb9fabd0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5a38a6d5cb9fabd0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5a38a6d5cb9fabd0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5a38a6d5cb9fabd0)]
    #[bench::space_run(args = (8usize), setup = setup_native_5a38a6d5cb9fabd0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5a38a6d5cb9fabd0)]
    #[bench::alternating(args = (10usize), setup = setup_native_5a38a6d5cb9fabd0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5a38a6d5cb9fabd0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5a38a6d5cb9fabd0)]
    fn native_5a38a6d5cb9fabd0(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5a38a6d5cb9fabd0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5a38a6d5cb9fabd0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5A38A6D5CB9FABD0,
        GROUP_NAME,
        "count_rust_import_export_s_sfrom_5a38a6d5cb9fabd0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5a38a6d5cb9fabd0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5a38a6d5cb9fabd0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5a38a6d5cb9fabd0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5a38a6d5cb9fabd0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5a38a6d5cb9fabd0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5a38a6d5cb9fabd0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5a38a6d5cb9fabd0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5a38a6d5cb9fabd0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5a38a6d5cb9fabd0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5a38a6d5cb9fabd0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5a38a6d5cb9fabd0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5a38a6d5cb9fabd0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5a38a6d5cb9fabd0)]
    fn rust_5a38a6d5cb9fabd0(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5a38a6d5cb9fabd0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5a38a6d5cb9fabd0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5A38A6D5CB9FABD0,
        GROUP_NAME,
        "count_rust_import_export_s_sfrom_5a38a6d5cb9fabd0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5a38a6d5cb9fabd0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5a38a6d5cb9fabd0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5a38a6d5cb9fabd0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5a38a6d5cb9fabd0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5a38a6d5cb9fabd0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5a38a6d5cb9fabd0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5a38a6d5cb9fabd0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5a38a6d5cb9fabd0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5a38a6d5cb9fabd0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5a38a6d5cb9fabd0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5a38a6d5cb9fabd0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5a38a6d5cb9fabd0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5a38a6d5cb9fabd0)]
    fn reference_5a38a6d5cb9fabd0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5a38a6d5cb9fabd0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c422e702e63253a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C422E702E63253A8,
        GROUP_NAME,
        "count_javascript_d_d_c422e702e63253a8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c422e702e63253a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c422e702e63253a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c422e702e63253a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c422e702e63253a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c422e702e63253a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c422e702e63253a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c422e702e63253a8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c422e702e63253a8)]
    #[bench::space_run(args = (8usize), setup = setup_native_c422e702e63253a8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c422e702e63253a8)]
    #[bench::alternating(args = (10usize), setup = setup_native_c422e702e63253a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c422e702e63253a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c422e702e63253a8)]
    fn native_c422e702e63253a8(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c422e702e63253a8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c422e702e63253a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C422E702E63253A8, GROUP_NAME, "count_rust_d_d_c422e702e63253a8")]
    #[bench::empty(args = (0usize), setup = setup_rust_c422e702e63253a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c422e702e63253a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c422e702e63253a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c422e702e63253a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c422e702e63253a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c422e702e63253a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c422e702e63253a8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c422e702e63253a8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c422e702e63253a8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c422e702e63253a8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c422e702e63253a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c422e702e63253a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c422e702e63253a8)]
    fn rust_c422e702e63253a8(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c422e702e63253a8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c422e702e63253a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C422E702E63253A8,
        GROUP_NAME,
        "count_rust_d_d_c422e702e63253a8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c422e702e63253a8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c422e702e63253a8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c422e702e63253a8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c422e702e63253a8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c422e702e63253a8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c422e702e63253a8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c422e702e63253a8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c422e702e63253a8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c422e702e63253a8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c422e702e63253a8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c422e702e63253a8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c422e702e63253a8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c422e702e63253a8)]
    fn reference_c422e702e63253a8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c422e702e63253a8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1da7180e8e651975(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1DA7180E8E651975,
        GROUP_NAME,
        "count_javascript_d_d_d_d_1da7180e8e651975"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1da7180e8e651975)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1da7180e8e651975)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1da7180e8e651975)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1da7180e8e651975)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1da7180e8e651975)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1da7180e8e651975)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1da7180e8e651975)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1da7180e8e651975)]
    #[bench::space_run(args = (8usize), setup = setup_native_1da7180e8e651975)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1da7180e8e651975)]
    #[bench::alternating(args = (10usize), setup = setup_native_1da7180e8e651975)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1da7180e8e651975)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1da7180e8e651975)]
    fn native_1da7180e8e651975(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1da7180e8e651975"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1da7180e8e651975(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1DA7180E8E651975,
        GROUP_NAME,
        "count_rust_d_d_d_d_1da7180e8e651975"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1da7180e8e651975)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1da7180e8e651975)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1da7180e8e651975)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1da7180e8e651975)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1da7180e8e651975)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1da7180e8e651975)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1da7180e8e651975)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1da7180e8e651975)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1da7180e8e651975)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1da7180e8e651975)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1da7180e8e651975)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1da7180e8e651975)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1da7180e8e651975)]
    fn rust_1da7180e8e651975(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1da7180e8e651975"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1da7180e8e651975(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1DA7180E8E651975,
        GROUP_NAME,
        "count_rust_d_d_d_d_1da7180e8e651975"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1da7180e8e651975)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1da7180e8e651975)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1da7180e8e651975)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1da7180e8e651975)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1da7180e8e651975)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1da7180e8e651975)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1da7180e8e651975)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1da7180e8e651975)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1da7180e8e651975)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1da7180e8e651975)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1da7180e8e651975)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1da7180e8e651975)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1da7180e8e651975)]
    fn reference_1da7180e8e651975(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1da7180e8e651975"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7a7f4fc715db6768(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7A7F4FC715DB6768,
        GROUP_NAME,
        "count_javascript_pattern_7a7f4fc715db6768"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7a7f4fc715db6768)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7a7f4fc715db6768)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7a7f4fc715db6768)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7a7f4fc715db6768)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7a7f4fc715db6768)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7a7f4fc715db6768)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7a7f4fc715db6768)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7a7f4fc715db6768)]
    #[bench::space_run(args = (8usize), setup = setup_native_7a7f4fc715db6768)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7a7f4fc715db6768)]
    #[bench::alternating(args = (10usize), setup = setup_native_7a7f4fc715db6768)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7a7f4fc715db6768)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7a7f4fc715db6768)]
    fn native_7a7f4fc715db6768(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7a7f4fc715db6768"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7a7f4fc715db6768(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7A7F4FC715DB6768,
        GROUP_NAME,
        "count_rust_pattern_7a7f4fc715db6768"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7a7f4fc715db6768)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7a7f4fc715db6768)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7a7f4fc715db6768)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7a7f4fc715db6768)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7a7f4fc715db6768)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7a7f4fc715db6768)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7a7f4fc715db6768)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7a7f4fc715db6768)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7a7f4fc715db6768)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7a7f4fc715db6768)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7a7f4fc715db6768)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7a7f4fc715db6768)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7a7f4fc715db6768)]
    fn rust_7a7f4fc715db6768(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7a7f4fc715db6768"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7a7f4fc715db6768(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7A7F4FC715DB6768,
        GROUP_NAME,
        "count_rust_pattern_7a7f4fc715db6768"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7a7f4fc715db6768)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7a7f4fc715db6768)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7a7f4fc715db6768)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7a7f4fc715db6768)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7a7f4fc715db6768)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7a7f4fc715db6768)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7a7f4fc715db6768)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7a7f4fc715db6768)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7a7f4fc715db6768)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7a7f4fc715db6768)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7a7f4fc715db6768)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7a7f4fc715db6768)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7a7f4fc715db6768)]
    fn reference_7a7f4fc715db6768(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7a7f4fc715db6768"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cbc9cde03295113a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CBC9CDE03295113A,
        GROUP_NAME,
        "count_javascript_s_s_cbc9cde03295113a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cbc9cde03295113a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cbc9cde03295113a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cbc9cde03295113a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cbc9cde03295113a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cbc9cde03295113a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cbc9cde03295113a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cbc9cde03295113a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cbc9cde03295113a)]
    #[bench::space_run(args = (8usize), setup = setup_native_cbc9cde03295113a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cbc9cde03295113a)]
    #[bench::alternating(args = (10usize), setup = setup_native_cbc9cde03295113a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cbc9cde03295113a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cbc9cde03295113a)]
    fn native_cbc9cde03295113a(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cbc9cde03295113a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cbc9cde03295113a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_CBC9CDE03295113A, GROUP_NAME, "count_rust_s_s_cbc9cde03295113a")]
    #[bench::empty(args = (0usize), setup = setup_rust_cbc9cde03295113a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cbc9cde03295113a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cbc9cde03295113a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cbc9cde03295113a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cbc9cde03295113a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cbc9cde03295113a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cbc9cde03295113a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cbc9cde03295113a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cbc9cde03295113a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cbc9cde03295113a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cbc9cde03295113a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cbc9cde03295113a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cbc9cde03295113a)]
    fn rust_cbc9cde03295113a(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cbc9cde03295113a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cbc9cde03295113a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CBC9CDE03295113A,
        GROUP_NAME,
        "count_rust_s_s_cbc9cde03295113a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cbc9cde03295113a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cbc9cde03295113a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cbc9cde03295113a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cbc9cde03295113a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cbc9cde03295113a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cbc9cde03295113a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cbc9cde03295113a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cbc9cde03295113a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cbc9cde03295113a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cbc9cde03295113a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cbc9cde03295113a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cbc9cde03295113a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cbc9cde03295113a)]
    fn reference_cbc9cde03295113a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cbc9cde03295113a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a081962b9f43cf53(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A081962B9F43CF53,
        GROUP_NAME,
        "count_rust_a_z_a_z_a081962b9f43cf53"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a081962b9f43cf53)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a081962b9f43cf53)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a081962b9f43cf53)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a081962b9f43cf53)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a081962b9f43cf53)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a081962b9f43cf53)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a081962b9f43cf53)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a081962b9f43cf53)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a081962b9f43cf53)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a081962b9f43cf53)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a081962b9f43cf53)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a081962b9f43cf53)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a081962b9f43cf53)]
    fn rust_a081962b9f43cf53(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a081962b9f43cf53"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a081962b9f43cf53(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A081962B9F43CF53,
        GROUP_NAME,
        "count_rust_a_z_a_z_a081962b9f43cf53"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a081962b9f43cf53)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a081962b9f43cf53)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a081962b9f43cf53)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a081962b9f43cf53)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a081962b9f43cf53)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a081962b9f43cf53)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a081962b9f43cf53)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a081962b9f43cf53)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a081962b9f43cf53)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a081962b9f43cf53)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a081962b9f43cf53)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a081962b9f43cf53)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a081962b9f43cf53)]
    fn reference_a081962b9f43cf53(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a081962b9f43cf53"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4e0cac911dcb8607(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4E0CAC911DCB8607,
        GROUP_NAME,
        "count_javascript_w_d_4e0cac911dcb8607"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4e0cac911dcb8607)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4e0cac911dcb8607)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4e0cac911dcb8607)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4e0cac911dcb8607)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4e0cac911dcb8607)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4e0cac911dcb8607)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4e0cac911dcb8607)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4e0cac911dcb8607)]
    #[bench::space_run(args = (8usize), setup = setup_native_4e0cac911dcb8607)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4e0cac911dcb8607)]
    #[bench::alternating(args = (10usize), setup = setup_native_4e0cac911dcb8607)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4e0cac911dcb8607)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4e0cac911dcb8607)]
    fn native_4e0cac911dcb8607(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4e0cac911dcb8607"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4e0cac911dcb8607(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_4E0CAC911DCB8607, GROUP_NAME, "count_rust_w_d_4e0cac911dcb8607")]
    #[bench::empty(args = (0usize), setup = setup_rust_4e0cac911dcb8607)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4e0cac911dcb8607)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4e0cac911dcb8607)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4e0cac911dcb8607)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4e0cac911dcb8607)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4e0cac911dcb8607)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4e0cac911dcb8607)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4e0cac911dcb8607)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4e0cac911dcb8607)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4e0cac911dcb8607)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4e0cac911dcb8607)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4e0cac911dcb8607)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4e0cac911dcb8607)]
    fn rust_4e0cac911dcb8607(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4e0cac911dcb8607"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4e0cac911dcb8607(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4E0CAC911DCB8607,
        GROUP_NAME,
        "count_rust_w_d_4e0cac911dcb8607"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4e0cac911dcb8607)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4e0cac911dcb8607)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4e0cac911dcb8607)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4e0cac911dcb8607)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4e0cac911dcb8607)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4e0cac911dcb8607)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4e0cac911dcb8607)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4e0cac911dcb8607)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4e0cac911dcb8607)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4e0cac911dcb8607)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4e0cac911dcb8607)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4e0cac911dcb8607)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4e0cac911dcb8607)]
    fn reference_4e0cac911dcb8607(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4e0cac911dcb8607"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b7acf750869db5f1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B7ACF750869DB5F1,
        GROUP_NAME,
        "count_javascript_s_s_b7acf750869db5f1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b7acf750869db5f1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b7acf750869db5f1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b7acf750869db5f1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b7acf750869db5f1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b7acf750869db5f1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b7acf750869db5f1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b7acf750869db5f1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b7acf750869db5f1)]
    #[bench::space_run(args = (8usize), setup = setup_native_b7acf750869db5f1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b7acf750869db5f1)]
    #[bench::alternating(args = (10usize), setup = setup_native_b7acf750869db5f1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b7acf750869db5f1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b7acf750869db5f1)]
    fn native_b7acf750869db5f1(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b7acf750869db5f1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b7acf750869db5f1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B7ACF750869DB5F1, GROUP_NAME, "count_rust_s_s_b7acf750869db5f1")]
    #[bench::empty(args = (0usize), setup = setup_rust_b7acf750869db5f1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b7acf750869db5f1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b7acf750869db5f1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b7acf750869db5f1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b7acf750869db5f1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b7acf750869db5f1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b7acf750869db5f1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b7acf750869db5f1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b7acf750869db5f1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b7acf750869db5f1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b7acf750869db5f1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b7acf750869db5f1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b7acf750869db5f1)]
    fn rust_b7acf750869db5f1(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b7acf750869db5f1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b7acf750869db5f1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B7ACF750869DB5F1,
        GROUP_NAME,
        "count_rust_s_s_b7acf750869db5f1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b7acf750869db5f1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b7acf750869db5f1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b7acf750869db5f1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b7acf750869db5f1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b7acf750869db5f1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b7acf750869db5f1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b7acf750869db5f1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b7acf750869db5f1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b7acf750869db5f1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b7acf750869db5f1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b7acf750869db5f1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b7acf750869db5f1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b7acf750869db5f1)]
    fn reference_b7acf750869db5f1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b7acf750869db5f1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_62f2681ce2e377eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_62F2681CE2E377EB,
        GROUP_NAME,
        "count_javascript_s_62f2681ce2e377eb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_62f2681ce2e377eb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_62f2681ce2e377eb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_62f2681ce2e377eb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_62f2681ce2e377eb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_62f2681ce2e377eb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_62f2681ce2e377eb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_62f2681ce2e377eb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_62f2681ce2e377eb)]
    #[bench::space_run(args = (8usize), setup = setup_native_62f2681ce2e377eb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_62f2681ce2e377eb)]
    #[bench::alternating(args = (10usize), setup = setup_native_62f2681ce2e377eb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_62f2681ce2e377eb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_62f2681ce2e377eb)]
    fn native_62f2681ce2e377eb(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_62f2681ce2e377eb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_62f2681ce2e377eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_62F2681CE2E377EB, GROUP_NAME, "count_rust_s_62f2681ce2e377eb")]
    #[bench::empty(args = (0usize), setup = setup_rust_62f2681ce2e377eb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_62f2681ce2e377eb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_62f2681ce2e377eb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_62f2681ce2e377eb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_62f2681ce2e377eb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_62f2681ce2e377eb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_62f2681ce2e377eb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_62f2681ce2e377eb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_62f2681ce2e377eb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_62f2681ce2e377eb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_62f2681ce2e377eb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_62f2681ce2e377eb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_62f2681ce2e377eb)]
    fn rust_62f2681ce2e377eb(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_62f2681ce2e377eb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_62f2681ce2e377eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_62F2681CE2E377EB,
        GROUP_NAME,
        "count_rust_s_62f2681ce2e377eb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_62f2681ce2e377eb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_62f2681ce2e377eb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_62f2681ce2e377eb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_62f2681ce2e377eb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_62f2681ce2e377eb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_62f2681ce2e377eb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_62f2681ce2e377eb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_62f2681ce2e377eb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_62f2681ce2e377eb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_62f2681ce2e377eb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_62f2681ce2e377eb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_62f2681ce2e377eb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_62f2681ce2e377eb)]
    fn reference_62f2681ce2e377eb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_62f2681ce2e377eb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_02c16e0ce4f809e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_02C16E0CE4F809E6,
        GROUP_NAME,
        "count_javascript_pattern_02c16e0ce4f809e6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_02c16e0ce4f809e6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_02c16e0ce4f809e6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_02c16e0ce4f809e6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_02c16e0ce4f809e6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_02c16e0ce4f809e6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_02c16e0ce4f809e6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_02c16e0ce4f809e6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_02c16e0ce4f809e6)]
    #[bench::space_run(args = (8usize), setup = setup_native_02c16e0ce4f809e6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_02c16e0ce4f809e6)]
    #[bench::alternating(args = (10usize), setup = setup_native_02c16e0ce4f809e6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_02c16e0ce4f809e6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_02c16e0ce4f809e6)]
    fn native_02c16e0ce4f809e6(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_02c16e0ce4f809e6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_02c16e0ce4f809e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_02C16E0CE4F809E6,
        GROUP_NAME,
        "count_rust_pattern_02c16e0ce4f809e6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_02c16e0ce4f809e6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_02c16e0ce4f809e6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_02c16e0ce4f809e6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_02c16e0ce4f809e6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_02c16e0ce4f809e6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_02c16e0ce4f809e6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_02c16e0ce4f809e6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_02c16e0ce4f809e6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_02c16e0ce4f809e6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_02c16e0ce4f809e6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_02c16e0ce4f809e6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_02c16e0ce4f809e6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_02c16e0ce4f809e6)]
    fn rust_02c16e0ce4f809e6(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_02c16e0ce4f809e6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_02c16e0ce4f809e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_02C16E0CE4F809E6,
        GROUP_NAME,
        "count_rust_pattern_02c16e0ce4f809e6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_02c16e0ce4f809e6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_02c16e0ce4f809e6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_02c16e0ce4f809e6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_02c16e0ce4f809e6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_02c16e0ce4f809e6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_02c16e0ce4f809e6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_02c16e0ce4f809e6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_02c16e0ce4f809e6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_02c16e0ce4f809e6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_02c16e0ce4f809e6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_02c16e0ce4f809e6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_02c16e0ce4f809e6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_02c16e0ce4f809e6)]
    fn reference_02c16e0ce4f809e6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_02c16e0ce4f809e6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4e1b9a1f8f365c86(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4E1B9A1F8F365C86,
        GROUP_NAME,
        "count_javascript_r_n_n_r_4e1b9a1f8f365c86"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4e1b9a1f8f365c86)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4e1b9a1f8f365c86)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4e1b9a1f8f365c86)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4e1b9a1f8f365c86)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4e1b9a1f8f365c86)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4e1b9a1f8f365c86)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4e1b9a1f8f365c86)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4e1b9a1f8f365c86)]
    #[bench::space_run(args = (8usize), setup = setup_native_4e1b9a1f8f365c86)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4e1b9a1f8f365c86)]
    #[bench::alternating(args = (10usize), setup = setup_native_4e1b9a1f8f365c86)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4e1b9a1f8f365c86)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4e1b9a1f8f365c86)]
    fn native_4e1b9a1f8f365c86(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4e1b9a1f8f365c86"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4e1b9a1f8f365c86(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4E1B9A1F8F365C86,
        GROUP_NAME,
        "count_rust_r_n_n_r_4e1b9a1f8f365c86"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4e1b9a1f8f365c86)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4e1b9a1f8f365c86)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4e1b9a1f8f365c86)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4e1b9a1f8f365c86)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4e1b9a1f8f365c86)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4e1b9a1f8f365c86)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4e1b9a1f8f365c86)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4e1b9a1f8f365c86)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4e1b9a1f8f365c86)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4e1b9a1f8f365c86)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4e1b9a1f8f365c86)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4e1b9a1f8f365c86)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4e1b9a1f8f365c86)]
    fn rust_4e1b9a1f8f365c86(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4e1b9a1f8f365c86"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4e1b9a1f8f365c86(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4E1B9A1F8F365C86,
        GROUP_NAME,
        "count_rust_r_n_n_r_4e1b9a1f8f365c86"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4e1b9a1f8f365c86)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4e1b9a1f8f365c86)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4e1b9a1f8f365c86)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4e1b9a1f8f365c86)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4e1b9a1f8f365c86)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4e1b9a1f8f365c86)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4e1b9a1f8f365c86)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4e1b9a1f8f365c86)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4e1b9a1f8f365c86)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4e1b9a1f8f365c86)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4e1b9a1f8f365c86)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4e1b9a1f8f365c86)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4e1b9a1f8f365c86)]
    fn reference_4e1b9a1f8f365c86(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4e1b9a1f8f365c86"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_909447b17f88e92a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_909447B17F88E92A,
        GROUP_NAME,
        "count_rust_pattern_909447b17f88e92a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_909447b17f88e92a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_909447b17f88e92a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_909447b17f88e92a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_909447b17f88e92a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_909447b17f88e92a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_909447b17f88e92a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_909447b17f88e92a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_909447b17f88e92a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_909447b17f88e92a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_909447b17f88e92a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_909447b17f88e92a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_909447b17f88e92a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_909447b17f88e92a)]
    fn rust_909447b17f88e92a(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_909447b17f88e92a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_909447b17f88e92a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_909447B17F88E92A,
        GROUP_NAME,
        "count_rust_pattern_909447b17f88e92a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_909447b17f88e92a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_909447b17f88e92a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_909447b17f88e92a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_909447b17f88e92a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_909447b17f88e92a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_909447b17f88e92a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_909447b17f88e92a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_909447b17f88e92a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_909447b17f88e92a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_909447b17f88e92a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_909447b17f88e92a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_909447b17f88e92a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_909447b17f88e92a)]
    fn reference_909447b17f88e92a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_909447b17f88e92a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b1ae31b5c4cac1d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B1AE31B5C4CAC1D1,
        GROUP_NAME,
        "count_rust_u_0_9a_f_b1ae31b5c4cac1d1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b1ae31b5c4cac1d1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b1ae31b5c4cac1d1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b1ae31b5c4cac1d1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b1ae31b5c4cac1d1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b1ae31b5c4cac1d1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b1ae31b5c4cac1d1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b1ae31b5c4cac1d1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b1ae31b5c4cac1d1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b1ae31b5c4cac1d1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b1ae31b5c4cac1d1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b1ae31b5c4cac1d1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b1ae31b5c4cac1d1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b1ae31b5c4cac1d1)]
    fn rust_b1ae31b5c4cac1d1(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b1ae31b5c4cac1d1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b1ae31b5c4cac1d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B1AE31B5C4CAC1D1,
        GROUP_NAME,
        "count_rust_u_0_9a_f_b1ae31b5c4cac1d1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b1ae31b5c4cac1d1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b1ae31b5c4cac1d1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b1ae31b5c4cac1d1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b1ae31b5c4cac1d1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b1ae31b5c4cac1d1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b1ae31b5c4cac1d1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b1ae31b5c4cac1d1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b1ae31b5c4cac1d1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b1ae31b5c4cac1d1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b1ae31b5c4cac1d1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b1ae31b5c4cac1d1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b1ae31b5c4cac1d1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b1ae31b5c4cac1d1)]
    fn reference_b1ae31b5c4cac1d1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b1ae31b5c4cac1d1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1986fa3424cf9db8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1986FA3424CF9DB8,
        GROUP_NAME,
        "count_javascript_s_s_1986fa3424cf9db8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1986fa3424cf9db8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1986fa3424cf9db8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1986fa3424cf9db8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1986fa3424cf9db8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1986fa3424cf9db8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1986fa3424cf9db8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1986fa3424cf9db8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1986fa3424cf9db8)]
    #[bench::space_run(args = (8usize), setup = setup_native_1986fa3424cf9db8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1986fa3424cf9db8)]
    #[bench::alternating(args = (10usize), setup = setup_native_1986fa3424cf9db8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1986fa3424cf9db8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1986fa3424cf9db8)]
    fn native_1986fa3424cf9db8(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1986fa3424cf9db8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1986fa3424cf9db8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1986FA3424CF9DB8, GROUP_NAME, "count_rust_s_s_1986fa3424cf9db8")]
    #[bench::empty(args = (0usize), setup = setup_rust_1986fa3424cf9db8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1986fa3424cf9db8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1986fa3424cf9db8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1986fa3424cf9db8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1986fa3424cf9db8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1986fa3424cf9db8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1986fa3424cf9db8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1986fa3424cf9db8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1986fa3424cf9db8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1986fa3424cf9db8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1986fa3424cf9db8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1986fa3424cf9db8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1986fa3424cf9db8)]
    fn rust_1986fa3424cf9db8(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1986fa3424cf9db8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1986fa3424cf9db8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1986FA3424CF9DB8,
        GROUP_NAME,
        "count_rust_s_s_1986fa3424cf9db8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1986fa3424cf9db8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1986fa3424cf9db8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1986fa3424cf9db8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1986fa3424cf9db8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1986fa3424cf9db8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1986fa3424cf9db8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1986fa3424cf9db8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1986fa3424cf9db8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1986fa3424cf9db8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1986fa3424cf9db8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1986fa3424cf9db8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1986fa3424cf9db8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1986fa3424cf9db8)]
    fn reference_1986fa3424cf9db8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1986fa3424cf9db8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2ba69499fa6e88f1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2BA69499FA6E88F1,
        GROUP_NAME,
        "count_rust_pattern_2ba69499fa6e88f1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2ba69499fa6e88f1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2ba69499fa6e88f1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2ba69499fa6e88f1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2ba69499fa6e88f1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2ba69499fa6e88f1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2ba69499fa6e88f1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2ba69499fa6e88f1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2ba69499fa6e88f1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2ba69499fa6e88f1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2ba69499fa6e88f1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2ba69499fa6e88f1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2ba69499fa6e88f1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2ba69499fa6e88f1)]
    fn rust_2ba69499fa6e88f1(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2ba69499fa6e88f1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2ba69499fa6e88f1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2BA69499FA6E88F1,
        GROUP_NAME,
        "count_rust_pattern_2ba69499fa6e88f1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2ba69499fa6e88f1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2ba69499fa6e88f1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2ba69499fa6e88f1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2ba69499fa6e88f1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2ba69499fa6e88f1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2ba69499fa6e88f1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2ba69499fa6e88f1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2ba69499fa6e88f1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2ba69499fa6e88f1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2ba69499fa6e88f1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2ba69499fa6e88f1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2ba69499fa6e88f1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2ba69499fa6e88f1)]
    fn reference_2ba69499fa6e88f1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2ba69499fa6e88f1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8aea9e1a84cdbc0a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8AEA9E1A84CDBC0A,
        GROUP_NAME,
        "count_javascript_pattern_8aea9e1a84cdbc0a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8aea9e1a84cdbc0a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8aea9e1a84cdbc0a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8aea9e1a84cdbc0a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8aea9e1a84cdbc0a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8aea9e1a84cdbc0a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8aea9e1a84cdbc0a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8aea9e1a84cdbc0a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8aea9e1a84cdbc0a)]
    #[bench::space_run(args = (8usize), setup = setup_native_8aea9e1a84cdbc0a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8aea9e1a84cdbc0a)]
    #[bench::alternating(args = (10usize), setup = setup_native_8aea9e1a84cdbc0a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8aea9e1a84cdbc0a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8aea9e1a84cdbc0a)]
    fn native_8aea9e1a84cdbc0a(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8aea9e1a84cdbc0a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8aea9e1a84cdbc0a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8AEA9E1A84CDBC0A,
        GROUP_NAME,
        "count_rust_pattern_8aea9e1a84cdbc0a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8aea9e1a84cdbc0a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8aea9e1a84cdbc0a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8aea9e1a84cdbc0a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8aea9e1a84cdbc0a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8aea9e1a84cdbc0a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8aea9e1a84cdbc0a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8aea9e1a84cdbc0a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8aea9e1a84cdbc0a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8aea9e1a84cdbc0a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8aea9e1a84cdbc0a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8aea9e1a84cdbc0a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8aea9e1a84cdbc0a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8aea9e1a84cdbc0a)]
    fn rust_8aea9e1a84cdbc0a(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8aea9e1a84cdbc0a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8aea9e1a84cdbc0a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8AEA9E1A84CDBC0A,
        GROUP_NAME,
        "count_rust_pattern_8aea9e1a84cdbc0a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8aea9e1a84cdbc0a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8aea9e1a84cdbc0a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8aea9e1a84cdbc0a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8aea9e1a84cdbc0a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8aea9e1a84cdbc0a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8aea9e1a84cdbc0a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8aea9e1a84cdbc0a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8aea9e1a84cdbc0a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8aea9e1a84cdbc0a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8aea9e1a84cdbc0a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8aea9e1a84cdbc0a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8aea9e1a84cdbc0a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8aea9e1a84cdbc0a)]
    fn reference_8aea9e1a84cdbc0a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8aea9e1a84cdbc0a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_50c6d6f587f11475(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_50C6D6F587F11475,
        GROUP_NAME,
        "count_rust_r_n_n_u2028_50c6d6f587f11475"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_50c6d6f587f11475)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_50c6d6f587f11475)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_50c6d6f587f11475)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_50c6d6f587f11475)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_50c6d6f587f11475)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_50c6d6f587f11475)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_50c6d6f587f11475)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_50c6d6f587f11475)]
    #[bench::space_run(args = (8usize), setup = setup_rust_50c6d6f587f11475)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_50c6d6f587f11475)]
    #[bench::alternating(args = (10usize), setup = setup_rust_50c6d6f587f11475)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_50c6d6f587f11475)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_50c6d6f587f11475)]
    fn rust_50c6d6f587f11475(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_50c6d6f587f11475"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_50c6d6f587f11475(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_50C6D6F587F11475,
        GROUP_NAME,
        "count_rust_r_n_n_u2028_50c6d6f587f11475"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_50c6d6f587f11475)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_50c6d6f587f11475)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_50c6d6f587f11475)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_50c6d6f587f11475)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_50c6d6f587f11475)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_50c6d6f587f11475)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_50c6d6f587f11475)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_50c6d6f587f11475)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_50c6d6f587f11475)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_50c6d6f587f11475)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_50c6d6f587f11475)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_50c6d6f587f11475)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_50c6d6f587f11475)]
    fn reference_50c6d6f587f11475(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_50c6d6f587f11475"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3e64b97cbbbfdce1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3E64B97CBBBFDCE1,
        GROUP_NAME,
        "count_javascript_s_s_3e64b97cbbbfdce1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3e64b97cbbbfdce1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3e64b97cbbbfdce1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3e64b97cbbbfdce1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3e64b97cbbbfdce1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3e64b97cbbbfdce1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3e64b97cbbbfdce1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3e64b97cbbbfdce1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3e64b97cbbbfdce1)]
    #[bench::space_run(args = (8usize), setup = setup_native_3e64b97cbbbfdce1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3e64b97cbbbfdce1)]
    #[bench::alternating(args = (10usize), setup = setup_native_3e64b97cbbbfdce1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3e64b97cbbbfdce1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3e64b97cbbbfdce1)]
    fn native_3e64b97cbbbfdce1(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3e64b97cbbbfdce1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3e64b97cbbbfdce1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3E64B97CBBBFDCE1, GROUP_NAME, "count_rust_s_s_3e64b97cbbbfdce1")]
    #[bench::empty(args = (0usize), setup = setup_rust_3e64b97cbbbfdce1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3e64b97cbbbfdce1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3e64b97cbbbfdce1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3e64b97cbbbfdce1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3e64b97cbbbfdce1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3e64b97cbbbfdce1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3e64b97cbbbfdce1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3e64b97cbbbfdce1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3e64b97cbbbfdce1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3e64b97cbbbfdce1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3e64b97cbbbfdce1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3e64b97cbbbfdce1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3e64b97cbbbfdce1)]
    fn rust_3e64b97cbbbfdce1(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3e64b97cbbbfdce1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3e64b97cbbbfdce1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3E64B97CBBBFDCE1,
        GROUP_NAME,
        "count_rust_s_s_3e64b97cbbbfdce1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3e64b97cbbbfdce1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3e64b97cbbbfdce1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3e64b97cbbbfdce1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3e64b97cbbbfdce1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3e64b97cbbbfdce1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3e64b97cbbbfdce1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3e64b97cbbbfdce1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3e64b97cbbbfdce1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3e64b97cbbbfdce1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3e64b97cbbbfdce1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3e64b97cbbbfdce1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3e64b97cbbbfdce1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3e64b97cbbbfdce1)]
    fn reference_3e64b97cbbbfdce1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3e64b97cbbbfdce1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d23d25f2d19510e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D23D25F2D19510E6,
        GROUP_NAME,
        "count_javascript_namespace_w_d23d25f2d19510e6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d23d25f2d19510e6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d23d25f2d19510e6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d23d25f2d19510e6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d23d25f2d19510e6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d23d25f2d19510e6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d23d25f2d19510e6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d23d25f2d19510e6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d23d25f2d19510e6)]
    #[bench::space_run(args = (8usize), setup = setup_native_d23d25f2d19510e6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d23d25f2d19510e6)]
    #[bench::alternating(args = (10usize), setup = setup_native_d23d25f2d19510e6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d23d25f2d19510e6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d23d25f2d19510e6)]
    fn native_d23d25f2d19510e6(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d23d25f2d19510e6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d23d25f2d19510e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D23D25F2D19510E6,
        GROUP_NAME,
        "count_rust_namespace_w_d23d25f2d19510e6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d23d25f2d19510e6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d23d25f2d19510e6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d23d25f2d19510e6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d23d25f2d19510e6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d23d25f2d19510e6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d23d25f2d19510e6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d23d25f2d19510e6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d23d25f2d19510e6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d23d25f2d19510e6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d23d25f2d19510e6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d23d25f2d19510e6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d23d25f2d19510e6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d23d25f2d19510e6)]
    fn rust_d23d25f2d19510e6(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d23d25f2d19510e6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d23d25f2d19510e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D23D25F2D19510E6,
        GROUP_NAME,
        "count_rust_namespace_w_d23d25f2d19510e6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d23d25f2d19510e6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d23d25f2d19510e6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d23d25f2d19510e6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d23d25f2d19510e6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d23d25f2d19510e6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d23d25f2d19510e6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d23d25f2d19510e6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d23d25f2d19510e6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d23d25f2d19510e6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d23d25f2d19510e6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d23d25f2d19510e6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d23d25f2d19510e6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d23d25f2d19510e6)]
    fn reference_d23d25f2d19510e6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d23d25f2d19510e6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_985543bc8c648e8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_985543BC8C648E8C,
        GROUP_NAME,
        "count_javascript_w_985543bc8c648e8c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_985543bc8c648e8c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_985543bc8c648e8c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_985543bc8c648e8c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_985543bc8c648e8c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_985543bc8c648e8c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_985543bc8c648e8c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_985543bc8c648e8c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_985543bc8c648e8c)]
    #[bench::space_run(args = (8usize), setup = setup_native_985543bc8c648e8c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_985543bc8c648e8c)]
    #[bench::alternating(args = (10usize), setup = setup_native_985543bc8c648e8c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_985543bc8c648e8c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_985543bc8c648e8c)]
    fn native_985543bc8c648e8c(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_985543bc8c648e8c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_985543bc8c648e8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_985543BC8C648E8C, GROUP_NAME, "count_rust_w_985543bc8c648e8c")]
    #[bench::empty(args = (0usize), setup = setup_rust_985543bc8c648e8c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_985543bc8c648e8c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_985543bc8c648e8c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_985543bc8c648e8c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_985543bc8c648e8c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_985543bc8c648e8c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_985543bc8c648e8c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_985543bc8c648e8c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_985543bc8c648e8c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_985543bc8c648e8c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_985543bc8c648e8c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_985543bc8c648e8c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_985543bc8c648e8c)]
    fn rust_985543bc8c648e8c(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_985543bc8c648e8c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_985543bc8c648e8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_985543BC8C648E8C,
        GROUP_NAME,
        "count_rust_w_985543bc8c648e8c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_985543bc8c648e8c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_985543bc8c648e8c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_985543bc8c648e8c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_985543bc8c648e8c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_985543bc8c648e8c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_985543bc8c648e8c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_985543bc8c648e8c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_985543bc8c648e8c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_985543bc8c648e8c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_985543bc8c648e8c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_985543bc8c648e8c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_985543bc8c648e8c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_985543bc8c648e8c)]
    fn reference_985543bc8c648e8c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_985543bc8c648e8c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8d541149f98fbe6a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8D541149F98FBE6A,
        GROUP_NAME,
        "count_rust_r_n_r_n_8d541149f98fbe6a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8d541149f98fbe6a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8d541149f98fbe6a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8d541149f98fbe6a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8d541149f98fbe6a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8d541149f98fbe6a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8d541149f98fbe6a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8d541149f98fbe6a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8d541149f98fbe6a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8d541149f98fbe6a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8d541149f98fbe6a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8d541149f98fbe6a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8d541149f98fbe6a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8d541149f98fbe6a)]
    fn rust_8d541149f98fbe6a(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8d541149f98fbe6a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8d541149f98fbe6a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8D541149F98FBE6A,
        GROUP_NAME,
        "count_rust_r_n_r_n_8d541149f98fbe6a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8d541149f98fbe6a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8d541149f98fbe6a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8d541149f98fbe6a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8d541149f98fbe6a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8d541149f98fbe6a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8d541149f98fbe6a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8d541149f98fbe6a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8d541149f98fbe6a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8d541149f98fbe6a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8d541149f98fbe6a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8d541149f98fbe6a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8d541149f98fbe6a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8d541149f98fbe6a)]
    fn reference_8d541149f98fbe6a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8d541149f98fbe6a"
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
                criterion::BenchmarkId::new(NATIVE_1A833B8FC03DBC15.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1a833b8fc03dbc15(regime);
                    bencher.iter(|| native_1a833b8fc03dbc15(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1A833B8FC03DBC15.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1a833b8fc03dbc15(regime);
                    bencher.iter(|| rust_1a833b8fc03dbc15(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1A833B8FC03DBC15.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1a833b8fc03dbc15(regime);
                    bencher.iter(|| reference_1a833b8fc03dbc15(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DF3360E6F73A7B69.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_df3360e6f73a7b69(regime);
                    bencher.iter(|| native_df3360e6f73a7b69(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DF3360E6F73A7B69.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_df3360e6f73a7b69(regime);
                    bencher.iter(|| rust_df3360e6f73a7b69(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DF3360E6F73A7B69.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_df3360e6f73a7b69(regime);
                    bencher.iter(|| reference_df3360e6f73a7b69(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_231EE12ED8A6E6D7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_231ee12ed8a6e6d7(regime);
                    bencher.iter(|| rust_231ee12ed8a6e6d7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_231EE12ED8A6E6D7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_231ee12ed8a6e6d7(regime);
                    bencher.iter(|| reference_231ee12ed8a6e6d7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_619EBD7115E72E70.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_619ebd7115e72e70(regime);
                    bencher.iter(|| native_619ebd7115e72e70(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_619EBD7115E72E70.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_619ebd7115e72e70(regime);
                    bencher.iter(|| rust_619ebd7115e72e70(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_619EBD7115E72E70.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_619ebd7115e72e70(regime);
                    bencher.iter(|| reference_619ebd7115e72e70(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0EEA76392E2C9382.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0eea76392e2c9382(regime);
                    bencher.iter(|| native_0eea76392e2c9382(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0EEA76392E2C9382.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0eea76392e2c9382(regime);
                    bencher.iter(|| rust_0eea76392e2c9382(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0EEA76392E2C9382.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0eea76392e2c9382(regime);
                    bencher.iter(|| reference_0eea76392e2c9382(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C15813E7AED31AEB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c15813e7aed31aeb(regime);
                    bencher.iter(|| native_c15813e7aed31aeb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C15813E7AED31AEB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c15813e7aed31aeb(regime);
                    bencher.iter(|| rust_c15813e7aed31aeb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C15813E7AED31AEB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c15813e7aed31aeb(regime);
                    bencher.iter(|| reference_c15813e7aed31aeb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5A38A6D5CB9FABD0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5a38a6d5cb9fabd0(regime);
                    bencher.iter(|| native_5a38a6d5cb9fabd0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5A38A6D5CB9FABD0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5a38a6d5cb9fabd0(regime);
                    bencher.iter(|| rust_5a38a6d5cb9fabd0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5A38A6D5CB9FABD0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5a38a6d5cb9fabd0(regime);
                    bencher.iter(|| reference_5a38a6d5cb9fabd0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C422E702E63253A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c422e702e63253a8(regime);
                    bencher.iter(|| native_c422e702e63253a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C422E702E63253A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c422e702e63253a8(regime);
                    bencher.iter(|| rust_c422e702e63253a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C422E702E63253A8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c422e702e63253a8(regime);
                    bencher.iter(|| reference_c422e702e63253a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1DA7180E8E651975.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1da7180e8e651975(regime);
                    bencher.iter(|| native_1da7180e8e651975(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1DA7180E8E651975.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1da7180e8e651975(regime);
                    bencher.iter(|| rust_1da7180e8e651975(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1DA7180E8E651975.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1da7180e8e651975(regime);
                    bencher.iter(|| reference_1da7180e8e651975(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7A7F4FC715DB6768.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7a7f4fc715db6768(regime);
                    bencher.iter(|| native_7a7f4fc715db6768(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7A7F4FC715DB6768.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7a7f4fc715db6768(regime);
                    bencher.iter(|| rust_7a7f4fc715db6768(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7A7F4FC715DB6768.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7a7f4fc715db6768(regime);
                    bencher.iter(|| reference_7a7f4fc715db6768(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CBC9CDE03295113A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cbc9cde03295113a(regime);
                    bencher.iter(|| native_cbc9cde03295113a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CBC9CDE03295113A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cbc9cde03295113a(regime);
                    bencher.iter(|| rust_cbc9cde03295113a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CBC9CDE03295113A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cbc9cde03295113a(regime);
                    bencher.iter(|| reference_cbc9cde03295113a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A081962B9F43CF53.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a081962b9f43cf53(regime);
                    bencher.iter(|| rust_a081962b9f43cf53(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A081962B9F43CF53.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a081962b9f43cf53(regime);
                    bencher.iter(|| reference_a081962b9f43cf53(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4E0CAC911DCB8607.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4e0cac911dcb8607(regime);
                    bencher.iter(|| native_4e0cac911dcb8607(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4E0CAC911DCB8607.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4e0cac911dcb8607(regime);
                    bencher.iter(|| rust_4e0cac911dcb8607(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4E0CAC911DCB8607.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4e0cac911dcb8607(regime);
                    bencher.iter(|| reference_4e0cac911dcb8607(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B7ACF750869DB5F1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b7acf750869db5f1(regime);
                    bencher.iter(|| native_b7acf750869db5f1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B7ACF750869DB5F1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b7acf750869db5f1(regime);
                    bencher.iter(|| rust_b7acf750869db5f1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B7ACF750869DB5F1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b7acf750869db5f1(regime);
                    bencher.iter(|| reference_b7acf750869db5f1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_62F2681CE2E377EB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_62f2681ce2e377eb(regime);
                    bencher.iter(|| native_62f2681ce2e377eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_62F2681CE2E377EB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_62f2681ce2e377eb(regime);
                    bencher.iter(|| rust_62f2681ce2e377eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_62F2681CE2E377EB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_62f2681ce2e377eb(regime);
                    bencher.iter(|| reference_62f2681ce2e377eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_02C16E0CE4F809E6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_02c16e0ce4f809e6(regime);
                    bencher.iter(|| native_02c16e0ce4f809e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_02C16E0CE4F809E6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_02c16e0ce4f809e6(regime);
                    bencher.iter(|| rust_02c16e0ce4f809e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_02C16E0CE4F809E6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_02c16e0ce4f809e6(regime);
                    bencher.iter(|| reference_02c16e0ce4f809e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4E1B9A1F8F365C86.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4e1b9a1f8f365c86(regime);
                    bencher.iter(|| native_4e1b9a1f8f365c86(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4E1B9A1F8F365C86.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4e1b9a1f8f365c86(regime);
                    bencher.iter(|| rust_4e1b9a1f8f365c86(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4E1B9A1F8F365C86.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4e1b9a1f8f365c86(regime);
                    bencher.iter(|| reference_4e1b9a1f8f365c86(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_909447B17F88E92A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_909447b17f88e92a(regime);
                    bencher.iter(|| rust_909447b17f88e92a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_909447B17F88E92A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_909447b17f88e92a(regime);
                    bencher.iter(|| reference_909447b17f88e92a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B1AE31B5C4CAC1D1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b1ae31b5c4cac1d1(regime);
                    bencher.iter(|| rust_b1ae31b5c4cac1d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B1AE31B5C4CAC1D1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b1ae31b5c4cac1d1(regime);
                    bencher.iter(|| reference_b1ae31b5c4cac1d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1986FA3424CF9DB8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1986fa3424cf9db8(regime);
                    bencher.iter(|| native_1986fa3424cf9db8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1986FA3424CF9DB8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1986fa3424cf9db8(regime);
                    bencher.iter(|| rust_1986fa3424cf9db8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1986FA3424CF9DB8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1986fa3424cf9db8(regime);
                    bencher.iter(|| reference_1986fa3424cf9db8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2BA69499FA6E88F1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2ba69499fa6e88f1(regime);
                    bencher.iter(|| rust_2ba69499fa6e88f1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2BA69499FA6E88F1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2ba69499fa6e88f1(regime);
                    bencher.iter(|| reference_2ba69499fa6e88f1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8AEA9E1A84CDBC0A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8aea9e1a84cdbc0a(regime);
                    bencher.iter(|| native_8aea9e1a84cdbc0a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8AEA9E1A84CDBC0A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8aea9e1a84cdbc0a(regime);
                    bencher.iter(|| rust_8aea9e1a84cdbc0a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8AEA9E1A84CDBC0A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8aea9e1a84cdbc0a(regime);
                    bencher.iter(|| reference_8aea9e1a84cdbc0a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_50C6D6F587F11475.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_50c6d6f587f11475(regime);
                    bencher.iter(|| rust_50c6d6f587f11475(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_50C6D6F587F11475.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_50c6d6f587f11475(regime);
                    bencher.iter(|| reference_50c6d6f587f11475(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3E64B97CBBBFDCE1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3e64b97cbbbfdce1(regime);
                    bencher.iter(|| native_3e64b97cbbbfdce1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3E64B97CBBBFDCE1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3e64b97cbbbfdce1(regime);
                    bencher.iter(|| rust_3e64b97cbbbfdce1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3E64B97CBBBFDCE1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3e64b97cbbbfdce1(regime);
                    bencher.iter(|| reference_3e64b97cbbbfdce1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D23D25F2D19510E6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d23d25f2d19510e6(regime);
                    bencher.iter(|| native_d23d25f2d19510e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D23D25F2D19510E6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d23d25f2d19510e6(regime);
                    bencher.iter(|| rust_d23d25f2d19510e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D23D25F2D19510E6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d23d25f2d19510e6(regime);
                    bencher.iter(|| reference_d23d25f2d19510e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_985543BC8C648E8C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_985543bc8c648e8c(regime);
                    bencher.iter(|| native_985543bc8c648e8c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_985543BC8C648E8C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_985543bc8c648e8c(regime);
                    bencher.iter(|| rust_985543bc8c648e8c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_985543BC8C648E8C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_985543bc8c648e8c(regime);
                    bencher.iter(|| reference_985543bc8c648e8c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8D541149F98FBE6A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8d541149f98fbe6a(regime);
                    bencher.iter(|| rust_8d541149f98fbe6a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8D541149F98FBE6A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8d541149f98fbe6a(regime);
                    bencher.iter(|| reference_8d541149f98fbe6a(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_1A833B8FC03DBC15 , RUST_1A833B8FC03DBC15 , REFERENCE_1A833B8FC03DBC15 , NATIVE_DF3360E6F73A7B69 , RUST_DF3360E6F73A7B69 , REFERENCE_DF3360E6F73A7B69 , RUST_231EE12ED8A6E6D7 , REFERENCE_231EE12ED8A6E6D7 , NATIVE_619EBD7115E72E70 , RUST_619EBD7115E72E70 , REFERENCE_619EBD7115E72E70 , NATIVE_0EEA76392E2C9382 , RUST_0EEA76392E2C9382 , REFERENCE_0EEA76392E2C9382 , NATIVE_C15813E7AED31AEB , RUST_C15813E7AED31AEB , REFERENCE_C15813E7AED31AEB , NATIVE_5A38A6D5CB9FABD0 , RUST_5A38A6D5CB9FABD0 , REFERENCE_5A38A6D5CB9FABD0 , NATIVE_C422E702E63253A8 , RUST_C422E702E63253A8 , REFERENCE_C422E702E63253A8 , NATIVE_1DA7180E8E651975 , RUST_1DA7180E8E651975 , REFERENCE_1DA7180E8E651975 , NATIVE_7A7F4FC715DB6768 , RUST_7A7F4FC715DB6768 , REFERENCE_7A7F4FC715DB6768 , NATIVE_CBC9CDE03295113A , RUST_CBC9CDE03295113A , REFERENCE_CBC9CDE03295113A , RUST_A081962B9F43CF53 , REFERENCE_A081962B9F43CF53 , NATIVE_4E0CAC911DCB8607 , RUST_4E0CAC911DCB8607 , REFERENCE_4E0CAC911DCB8607 , NATIVE_B7ACF750869DB5F1 , RUST_B7ACF750869DB5F1 , REFERENCE_B7ACF750869DB5F1 , NATIVE_62F2681CE2E377EB , RUST_62F2681CE2E377EB , REFERENCE_62F2681CE2E377EB , NATIVE_02C16E0CE4F809E6 , RUST_02C16E0CE4F809E6 , REFERENCE_02C16E0CE4F809E6 , NATIVE_4E1B9A1F8F365C86 , RUST_4E1B9A1F8F365C86 , REFERENCE_4E1B9A1F8F365C86 , RUST_909447B17F88E92A , REFERENCE_909447B17F88E92A , RUST_B1AE31B5C4CAC1D1 , REFERENCE_B1AE31B5C4CAC1D1 , NATIVE_1986FA3424CF9DB8 , RUST_1986FA3424CF9DB8 , REFERENCE_1986FA3424CF9DB8 , RUST_2BA69499FA6E88F1 , REFERENCE_2BA69499FA6E88F1 , NATIVE_8AEA9E1A84CDBC0A , RUST_8AEA9E1A84CDBC0A , REFERENCE_8AEA9E1A84CDBC0A , RUST_50C6D6F587F11475 , REFERENCE_50C6D6F587F11475 , NATIVE_3E64B97CBBBFDCE1 , RUST_3E64B97CBBBFDCE1 , REFERENCE_3E64B97CBBBFDCE1 , NATIVE_D23D25F2D19510E6 , RUST_D23D25F2D19510E6 , REFERENCE_D23D25F2D19510E6 , NATIVE_985543BC8C648E8C , RUST_985543BC8C648E8C , REFERENCE_985543BC8C648E8C , RUST_8D541149F98FBE6A , REFERENCE_8D541149F98FBE6A] , } , } ,);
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
