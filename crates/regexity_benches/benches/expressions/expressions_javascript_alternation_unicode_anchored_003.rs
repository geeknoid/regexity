//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_alternation_unicode_anchored_003";
regexity::regex!(
    Native0,
    "^(?:\\'(?:[^\\\\\\']|\\\\[\\s\\S])*(?:\\'|$)|\\\"(?:[^\\\\\\\"]|\\\\[\\s\\S])*(?:\\\"|$)|\\`(?:[^\\\\\\`]|\\\\[\\s\\S])*(?:\\`|$))",
    dialect = JavaScript
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "^(?:\\'(?:[^\\\\\\']|\\\\[\\s\\S])*(?:\\'|$)|\\\"(?:[^\\\\\\\"]|\\\\[\\s\\S])*(?:\\\"|$)|\\`(?:[^\\\\\\`]|\\\\[\\s\\S])*(?:\\`|$))",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^(?:\\d+|\\d+\\.\\d+)$", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^(?:\\d+|\\d+\\.\\d+)$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "(?:^\\uFEFF?|^\\s*\\n)(---|\\+\\+\\+)",
    dialect = JavaScript
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "(?:^\\uFEFF?|^\\s*\\n)(---|\\+\\+\\+)",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "(?:^\\uFEFF?|^\\s*\\n)(?:---|\\+\\+\\+)([\\s\\S]*?\\n)(?:---|\\+\\+\\+)",
    dialect = JavaScript
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "(?:^\\uFEFF?|^\\s*\\n)(?:---|\\+\\+\\+)([\\s\\S]*?\\n)(?:---|\\+\\+\\+)",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^(?:[\\d^=v<>~]|[*xX]$)", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^(?:[\\d^=v<>~]|[*xX]$)", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^(?:0|[1-9]\\d*)$", dialect = JavaScript);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^(?:0|[1-9]\\d*)$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^(?:0|[1-9]\\d{0,2})$", dialect = JavaScript);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^(?:0|[1-9]\\d{0,2})$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "^>|^(?:[*+-]|#{1,6}|\\d+[).])$",
    dialect = JavaScript
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^>|^(?:[*+-]|#{1,6}|\\d+[).])$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^(?:jsr:|npm:)(.*)", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^(?:jsr:|npm:)(.*)", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "^(?:ERROR|WARNING): \\d+:(\\d+): (.*)",
    dialect = JavaScript
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "^(?:ERROR|WARNING): \\d+:(\\d+): (.*)",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "^(?:about|app|app-storage|.+-extension|file|res|widget):$",
    dialect = JavaScript
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "^(?:about|app|app-storage|.+-extension|file|res|widget):$",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "^(?:github|gitlab|bitbucket|gist):\\/?[^/.]+\\/?",
    dialect = JavaScript
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "^(?:github|gitlab|bitbucket|gist):\\/?[^/.]+\\/?",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "\\bstack\\b.*\\b(exceeded|overflow)\\b",
    dialect = JavaScript
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "\\bstack\\b.*\\b(exceeded|overflow)\\b",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "\\btype\\s*=\\s*(?:\"([^\"]+)\"|'([^']+)'|([^\\s'\">]+))",
    dialect = JavaScript
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "\\btype\\s*=\\s*(?:\"([^\"]+)\"|'([^']+)'|([^\\s'\">]+))",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "\\bcontext\\s*=\\s*(?:\"([^\"]+)\"|'([^']+)'|([^\\s'\">]+))",
    dialect = JavaScript
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "\\bcontext\\s*=\\s*(?:\"([^\"]+)\"|'([^']+)'|([^\\s'\">]+))",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "\\bsrc\\s*=\\s*(?:\"([^\"]+)\"|'([^']+)'|([^\\s'\">]+))",
    dialect = JavaScript
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "\\bsrc\\s*=\\s*(?:\"([^\"]+)\"|'([^']+)'|([^\\s'\">]+))",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "\\blang\\s*=\\s*(?:\"([^\"]+)\"|'([^']+)'|([^\\s'\">]+))",
    dialect = JavaScript
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "\\blang\\s*=\\s*(?:\"([^\"]+)\"|'([^']+)'|([^\\s'\">]+))",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "[\\n:](\\s|$)", dialect = JavaScript);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "[\\n:](\\s|$)", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "(?:\\?|&)worker_file&type=(\\w+)(?:&|$)",
    dialect = JavaScript
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "(?:\\?|&)worker_file&type=(\\w+)(?:&|$)",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "[?&]html-proxy=?(?:&inline-css)?(?:&style-attr)?&index=(\\d+)\\.(?:js|css)$",
    dialect = JavaScript
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "[?&]html-proxy=?(?:&inline-css)?(?:&style-attr)?&index=(\\d+)\\.(?:js|css)$",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "[_.\\- ]+([\\p{Alpha}\\p{N}_]|$)",
    dialect = JavaScript
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "[_.\\- ]+([\\p{Alpha}\\p{N}_]|$)", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "\\d+([\\p{Alpha}\\p{N}_]|$)",
    dialect = JavaScript
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "\\d+([\\p{Alpha}\\p{N}_]|$)", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, ".*\\.(html|htm|json)$", dialect = JavaScript);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, ".*\\.(html|htm|json)$", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    ".*astro.config.(?:mjs|mts|cjs|cts|js|ts)$",
    dialect = JavaScript
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    ".*astro.config.(?:mjs|mts|cjs|cts|js|ts)$",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "from(\\/\\*|\\s)(?:[\\s\\S]+)$",
    dialect = JavaScript
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "from(\\/\\*|\\s)(?:[\\s\\S]+)$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "\\.[^.]+(?:\\?|$)", dialect = JavaScript);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "\\.[^.]+(?:\\?|$)", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "\\.(?:tgz|tar.gz|tar)$", dialect = JavaScript);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "\\.(?:tgz|tar.gz|tar)$", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "(?:^|\\r?\\n) *@(\\S+) *([^\\n\\r]*)",
    dialect = JavaScript
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "(?:^|\\r?\\n) *@(\\S+) *([^\\n\\r]*)",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "(?:^|[-_])\\w", dialect = JavaScript);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "(?:^|[-_])\\w", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "(?:^|\\s)--experimental-package-map\\s+(?:\"(?:\\\\.|[^\"\\\\])*\"|'(?:\\\\.|[^'\\\\])*'|\\S+)",
    dialect = JavaScript
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "(?:^|\\s)--experimental-package-map\\s+(?:\"(?:\\\\.|[^\"\\\\])*\"|'(?:\\\\.|[^'\\\\])*'|\\S+)",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "(?:^|\\s)<\\s*(\\d+\\.\\d+\\.\\d[\\w\\-.+]*)\\s*$",
    dialect = JavaScript
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "(?:^|\\s)<\\s*(\\d+\\.\\d+\\.\\d[\\w\\-.+]*)\\s*$",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "(?:^|\\s)<=\\s*(\\d+\\.\\d+\\.\\d[\\w\\-.+]*)\\s*$",
    dialect = JavaScript
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "(?:^|\\s)<=\\s*(\\d+\\.\\d+\\.\\d[\\w\\-.+]*)\\s*$",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 9167usize,
        id: "eb1618dbbec738a2",
        pattern: "^(?:\\'(?:[^\\\\\\']|\\\\[\\s\\S])*(?:\\'|$)|\\\"(?:[^\\\\\\\"]|\\\\[\\s\\S])*(?:\\\"|$)|\\`(?:[^\\\\\\`]|\\\\[\\s\\S])*(?:\\`|$))",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/manual/resources/prettify.js",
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
        index: 9219usize,
        id: "ee546fe82cb34ff8",
        pattern: "^(?:\\d+|\\d+\\.\\d+)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-js/print/key.js",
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
        index: 1032usize,
        id: "f8b11617cbc13436",
        pattern: "(?:^\\uFEFF?|^\\s*\\n)(---|\\+\\+\\+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/internal-helpers/src/frontmatter.ts",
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
        index: 1033usize,
        id: "975ccd9323aab95f",
        pattern: "(?:^\\uFEFF?|^\\s*\\n)(?:---|\\+\\+\\+)([\\s\\S]*?\\n)(?:---|\\+\\+\\+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/internal-helpers/src/frontmatter.ts",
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
        index: 9144usize,
        id: "c5f631d55600ab5c",
        pattern: "^(?:[\\d^=v<>~]|[*xX]$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/sharing/utils.js",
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
        index: 9067usize,
        id: "add1e360498e7236",
        pattern: "^(?:0|[1-9]\\d*)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/lodash/lodash/blob/a666ba591064c8011988275790ad7d625279f09c/lodash.js",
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
        index: 9069usize,
        id: "331f3cb954722610",
        pattern: "^(?:0|[1-9]\\d{0,2})$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/axios/axios/blob/84a9f3b9a4f3244b8c8e818f557d64c7b964fb25/lib/helpers/shouldBypassProxy.js",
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
        index: 10628usize,
        id: "a86a4cb4cefbb41b",
        pattern: "^>|^(?:[*+-]|#{1,6}|\\d+[).])$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-markdown/print/whitespace.js",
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
        index: 9294usize,
        id: "d86412cadff67592",
        pattern: "^(?:jsr:|npm:)(.*)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/plugin-essentials/sources/suggestUtils.ts",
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
        index: 9102usize,
        id: "8dfdb04851cbc175",
        pattern: "^(?:ERROR|WARNING): \\d+:(\\d+): (.*)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/editor/js/Script.js",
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
        index: 9235usize,
        id: "d646c7addf462507",
        pattern: "^(?:about|app|app-storage|.+-extension|file|res|widget):$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jquery/jquery/blob/71c0dd14927c41d1aab5ce5ef2687d7808a4186b/src/ajax.js",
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
        index: 9271usize,
        id: "d20ae6f4763d4797",
        pattern: "^(?:github|gitlab|bitbucket|gist):\\/?[^/.]+\\/?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/sharing/utils.js",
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
        index: 7985usize,
        id: "7332c353f861f7f1",
        pattern: "\\bstack\\b.*\\b(exceeded|overflow)\\b",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/javascript/syntax.js",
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
        index: 7999usize,
        id: "840ea07248116c2f",
        pattern: "\\btype\\s*=\\s*(?:\"([^\"]+)\"|'([^']+)'|([^\\s'\">]+))",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/optimizer/scan.ts",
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
        index: 7886usize,
        id: "9c9f4a29262d706e",
        pattern: "\\bcontext\\s*=\\s*(?:\"([^\"]+)\"|'([^']+)'|([^\\s'\">]+))",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/optimizer/scan.ts",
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
        index: 7984usize,
        id: "ad5b098d299f6ce3",
        pattern: "\\bsrc\\s*=\\s*(?:\"([^\"]+)\"|'([^']+)'|([^\\s'\">]+))",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/optimizer/scan.ts",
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
        index: 7929usize,
        id: "bb5a2ee9f5e91fef",
        pattern: "\\blang\\s*=\\s*(?:\"([^\"]+)\"|'([^']+)'|([^\\s'\">]+))",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/optimizer/scan.ts",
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
        index: 5684usize,
        id: "8c61512b138fb3c5",
        pattern: "[\\n:](\\s|$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/yaml.ts",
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
        index: 985usize,
        id: "e550ef55aa51ec4f",
        pattern: "(?:\\?|&)worker_file&type=(\\w+)(?:&|$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/worker.ts",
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
        index: 5559usize,
        id: "1985620df00e4a35",
        pattern: "[?&]html-proxy=?(?:&inline-css)?(?:&style-attr)?&index=(\\d+)\\.(?:js|css)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/html.ts",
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
        index: 6123usize,
        id: "376c667c80418066",
        pattern: "[_.\\- ]+([\\p{Alpha}\\p{N}_]|$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/util/conventions.js",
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
        index: 8019usize,
        id: "e4ab619f4042daac",
        pattern: "\\d+([\\p{Alpha}\\p{N}_]|$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/util/conventions.js",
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
        index: 3481usize,
        id: "459304a306ea1cee",
        pattern: ".*\\.(html|htm|json)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/env/vite-plugin-import-meta-env.ts",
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
        index: 3509usize,
        id: "5f801e48258f4a78",
        pattern: ".*astro.config.(?:mjs|mts|cjs|cts|js|ts)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/core/dev/restart.ts",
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
        index: 13302usize,
        id: "bb9bc480ffdc197f",
        pattern: "from(\\/\\*|\\s)(?:[\\s\\S]+)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/CssParser.js",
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
        index: 6678usize,
        id: "0056c63c4afaac7b",
        pattern: "\\.[^.]+(?:\\?|$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/NormalModuleFactory.js",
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
        index: 6617usize,
        id: "04d69789b7330abb",
        pattern: "\\.(?:tgz|tar.gz|tar)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/resolving/local-resolver/src/parseBareSpecifier.ts",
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
        index: 1067usize,
        id: "0d0c9ce02c339dbc",
        pattern: "(?:^|\\r?\\n) *@(\\S+) *([^\\n\\r]*)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/jest-docblock/src/index.ts",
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
        index: 1047usize,
        id: "1d3b0f1aeacfaf3e",
        pattern: "(?:^|[-_])\\w",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/packages/runtime-core/src/component.ts",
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
        index: 1071usize,
        id: "ad0ab3ebecefded1",
        pattern: "(?:^|\\s)--experimental-package-map\\s+(?:\"(?:\\\\.|[^\"\\\\])*\"|'(?:\\\\.|[^'\\\\])*'|\\S+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/exec/lifecycle/src/index.ts",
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
        index: 1073usize,
        id: "4e64e569df230a20",
        pattern: "(?:^|\\s)<\\s*(\\d+\\.\\d+\\.\\d[\\w\\-.+]*)\\s*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/deps/compliance/audit/src/index.ts",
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
        index: 1072usize,
        id: "e501f267530451c3",
        pattern: "(?:^|\\s)<=\\s*(\\d+\\.\\d+\\.\\d[\\w\\-.+]*)\\s*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/deps/compliance/audit/src/index.ts",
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
    fn setup_rust_eb1618dbbec738a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EB1618DBBEC738A2,
        GROUP_NAME,
        "count_rust_s_s_s_s_eb1618dbbec738a2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eb1618dbbec738a2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eb1618dbbec738a2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eb1618dbbec738a2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eb1618dbbec738a2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eb1618dbbec738a2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eb1618dbbec738a2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eb1618dbbec738a2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eb1618dbbec738a2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eb1618dbbec738a2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eb1618dbbec738a2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eb1618dbbec738a2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eb1618dbbec738a2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eb1618dbbec738a2)]
    fn rust_eb1618dbbec738a2(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eb1618dbbec738a2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eb1618dbbec738a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EB1618DBBEC738A2,
        GROUP_NAME,
        "count_rust_s_s_s_s_eb1618dbbec738a2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eb1618dbbec738a2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eb1618dbbec738a2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eb1618dbbec738a2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eb1618dbbec738a2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eb1618dbbec738a2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eb1618dbbec738a2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eb1618dbbec738a2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eb1618dbbec738a2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eb1618dbbec738a2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eb1618dbbec738a2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eb1618dbbec738a2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eb1618dbbec738a2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eb1618dbbec738a2)]
    fn reference_eb1618dbbec738a2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eb1618dbbec738a2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ee546fe82cb34ff8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EE546FE82CB34FF8,
        GROUP_NAME,
        "count_javascript_d_d_d_ee546fe82cb34ff8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ee546fe82cb34ff8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ee546fe82cb34ff8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ee546fe82cb34ff8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ee546fe82cb34ff8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ee546fe82cb34ff8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ee546fe82cb34ff8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ee546fe82cb34ff8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ee546fe82cb34ff8)]
    #[bench::space_run(args = (8usize), setup = setup_native_ee546fe82cb34ff8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ee546fe82cb34ff8)]
    #[bench::alternating(args = (10usize), setup = setup_native_ee546fe82cb34ff8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ee546fe82cb34ff8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ee546fe82cb34ff8)]
    fn native_ee546fe82cb34ff8(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ee546fe82cb34ff8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ee546fe82cb34ff8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_EE546FE82CB34FF8, GROUP_NAME, "count_rust_d_d_d_ee546fe82cb34ff8")]
    #[bench::empty(args = (0usize), setup = setup_rust_ee546fe82cb34ff8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ee546fe82cb34ff8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ee546fe82cb34ff8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ee546fe82cb34ff8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ee546fe82cb34ff8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ee546fe82cb34ff8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ee546fe82cb34ff8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ee546fe82cb34ff8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ee546fe82cb34ff8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ee546fe82cb34ff8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ee546fe82cb34ff8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ee546fe82cb34ff8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ee546fe82cb34ff8)]
    fn rust_ee546fe82cb34ff8(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ee546fe82cb34ff8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ee546fe82cb34ff8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EE546FE82CB34FF8,
        GROUP_NAME,
        "count_rust_d_d_d_ee546fe82cb34ff8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ee546fe82cb34ff8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ee546fe82cb34ff8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ee546fe82cb34ff8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ee546fe82cb34ff8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ee546fe82cb34ff8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ee546fe82cb34ff8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ee546fe82cb34ff8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ee546fe82cb34ff8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ee546fe82cb34ff8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ee546fe82cb34ff8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ee546fe82cb34ff8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ee546fe82cb34ff8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ee546fe82cb34ff8)]
    fn reference_ee546fe82cb34ff8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ee546fe82cb34ff8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f8b11617cbc13436(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F8B11617CBC13436,
        GROUP_NAME,
        "count_javascript_ufeff_s_n_f8b11617cbc13436"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f8b11617cbc13436)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f8b11617cbc13436)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f8b11617cbc13436)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f8b11617cbc13436)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f8b11617cbc13436)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f8b11617cbc13436)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f8b11617cbc13436)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f8b11617cbc13436)]
    #[bench::space_run(args = (8usize), setup = setup_native_f8b11617cbc13436)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f8b11617cbc13436)]
    #[bench::alternating(args = (10usize), setup = setup_native_f8b11617cbc13436)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f8b11617cbc13436)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f8b11617cbc13436)]
    fn native_f8b11617cbc13436(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f8b11617cbc13436"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f8b11617cbc13436(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F8B11617CBC13436,
        GROUP_NAME,
        "count_rust_ufeff_s_n_f8b11617cbc13436"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f8b11617cbc13436)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f8b11617cbc13436)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f8b11617cbc13436)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f8b11617cbc13436)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f8b11617cbc13436)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f8b11617cbc13436)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f8b11617cbc13436)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f8b11617cbc13436)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f8b11617cbc13436)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f8b11617cbc13436)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f8b11617cbc13436)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f8b11617cbc13436)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f8b11617cbc13436)]
    fn rust_f8b11617cbc13436(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f8b11617cbc13436"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f8b11617cbc13436(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F8B11617CBC13436,
        GROUP_NAME,
        "count_rust_ufeff_s_n_f8b11617cbc13436"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f8b11617cbc13436)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f8b11617cbc13436)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f8b11617cbc13436)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f8b11617cbc13436)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f8b11617cbc13436)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f8b11617cbc13436)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f8b11617cbc13436)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f8b11617cbc13436)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f8b11617cbc13436)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f8b11617cbc13436)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f8b11617cbc13436)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f8b11617cbc13436)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f8b11617cbc13436)]
    fn reference_f8b11617cbc13436(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f8b11617cbc13436"
        );
        std::hint::black_box(result)
    }
    fn setup_native_975ccd9323aab95f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_975CCD9323AAB95F,
        GROUP_NAME,
        "count_javascript_ufeff_s_n_s_975ccd9323aab95f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_975ccd9323aab95f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_975ccd9323aab95f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_975ccd9323aab95f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_975ccd9323aab95f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_975ccd9323aab95f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_975ccd9323aab95f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_975ccd9323aab95f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_975ccd9323aab95f)]
    #[bench::space_run(args = (8usize), setup = setup_native_975ccd9323aab95f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_975ccd9323aab95f)]
    #[bench::alternating(args = (10usize), setup = setup_native_975ccd9323aab95f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_975ccd9323aab95f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_975ccd9323aab95f)]
    fn native_975ccd9323aab95f(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_975ccd9323aab95f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_975ccd9323aab95f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_975CCD9323AAB95F,
        GROUP_NAME,
        "count_rust_ufeff_s_n_s_975ccd9323aab95f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_975ccd9323aab95f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_975ccd9323aab95f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_975ccd9323aab95f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_975ccd9323aab95f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_975ccd9323aab95f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_975ccd9323aab95f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_975ccd9323aab95f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_975ccd9323aab95f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_975ccd9323aab95f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_975ccd9323aab95f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_975ccd9323aab95f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_975ccd9323aab95f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_975ccd9323aab95f)]
    fn rust_975ccd9323aab95f(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_975ccd9323aab95f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_975ccd9323aab95f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_975CCD9323AAB95F,
        GROUP_NAME,
        "count_rust_ufeff_s_n_s_975ccd9323aab95f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_975ccd9323aab95f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_975ccd9323aab95f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_975ccd9323aab95f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_975ccd9323aab95f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_975ccd9323aab95f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_975ccd9323aab95f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_975ccd9323aab95f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_975ccd9323aab95f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_975ccd9323aab95f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_975ccd9323aab95f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_975ccd9323aab95f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_975ccd9323aab95f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_975ccd9323aab95f)]
    fn reference_975ccd9323aab95f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_975ccd9323aab95f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c5f631d55600ab5c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C5F631D55600AB5C,
        GROUP_NAME,
        "count_javascript_d_v_xx_c5f631d55600ab5c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c5f631d55600ab5c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c5f631d55600ab5c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c5f631d55600ab5c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c5f631d55600ab5c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c5f631d55600ab5c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c5f631d55600ab5c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c5f631d55600ab5c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c5f631d55600ab5c)]
    #[bench::space_run(args = (8usize), setup = setup_native_c5f631d55600ab5c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c5f631d55600ab5c)]
    #[bench::alternating(args = (10usize), setup = setup_native_c5f631d55600ab5c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c5f631d55600ab5c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c5f631d55600ab5c)]
    fn native_c5f631d55600ab5c(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c5f631d55600ab5c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c5f631d55600ab5c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C5F631D55600AB5C,
        GROUP_NAME,
        "count_rust_d_v_xx_c5f631d55600ab5c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c5f631d55600ab5c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c5f631d55600ab5c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c5f631d55600ab5c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c5f631d55600ab5c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c5f631d55600ab5c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c5f631d55600ab5c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c5f631d55600ab5c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c5f631d55600ab5c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c5f631d55600ab5c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c5f631d55600ab5c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c5f631d55600ab5c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c5f631d55600ab5c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c5f631d55600ab5c)]
    fn rust_c5f631d55600ab5c(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c5f631d55600ab5c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c5f631d55600ab5c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C5F631D55600AB5C,
        GROUP_NAME,
        "count_rust_d_v_xx_c5f631d55600ab5c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c5f631d55600ab5c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c5f631d55600ab5c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c5f631d55600ab5c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c5f631d55600ab5c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c5f631d55600ab5c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c5f631d55600ab5c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c5f631d55600ab5c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c5f631d55600ab5c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c5f631d55600ab5c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c5f631d55600ab5c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c5f631d55600ab5c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c5f631d55600ab5c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c5f631d55600ab5c)]
    fn reference_c5f631d55600ab5c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c5f631d55600ab5c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_add1e360498e7236(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ADD1E360498E7236,
        GROUP_NAME,
        "count_javascript_0_1_9_d_add1e360498e7236"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_add1e360498e7236)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_add1e360498e7236)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_add1e360498e7236)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_add1e360498e7236)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_add1e360498e7236)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_add1e360498e7236)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_add1e360498e7236)]
    #[bench::zero_run(args = (7usize), setup = setup_native_add1e360498e7236)]
    #[bench::space_run(args = (8usize), setup = setup_native_add1e360498e7236)]
    #[bench::newline_run(args = (9usize), setup = setup_native_add1e360498e7236)]
    #[bench::alternating(args = (10usize), setup = setup_native_add1e360498e7236)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_add1e360498e7236)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_add1e360498e7236)]
    fn native_add1e360498e7236(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_add1e360498e7236"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_add1e360498e7236(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ADD1E360498E7236,
        GROUP_NAME,
        "count_rust_0_1_9_d_add1e360498e7236"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_add1e360498e7236)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_add1e360498e7236)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_add1e360498e7236)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_add1e360498e7236)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_add1e360498e7236)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_add1e360498e7236)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_add1e360498e7236)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_add1e360498e7236)]
    #[bench::space_run(args = (8usize), setup = setup_rust_add1e360498e7236)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_add1e360498e7236)]
    #[bench::alternating(args = (10usize), setup = setup_rust_add1e360498e7236)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_add1e360498e7236)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_add1e360498e7236)]
    fn rust_add1e360498e7236(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_add1e360498e7236"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_add1e360498e7236(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ADD1E360498E7236,
        GROUP_NAME,
        "count_rust_0_1_9_d_add1e360498e7236"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_add1e360498e7236)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_add1e360498e7236)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_add1e360498e7236)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_add1e360498e7236)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_add1e360498e7236)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_add1e360498e7236)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_add1e360498e7236)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_add1e360498e7236)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_add1e360498e7236)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_add1e360498e7236)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_add1e360498e7236)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_add1e360498e7236)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_add1e360498e7236)]
    fn reference_add1e360498e7236(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_add1e360498e7236"
        );
        std::hint::black_box(result)
    }
    fn setup_native_331f3cb954722610(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_331F3CB954722610,
        GROUP_NAME,
        "count_javascript_0_1_9_d_331f3cb954722610"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_331f3cb954722610)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_331f3cb954722610)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_331f3cb954722610)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_331f3cb954722610)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_331f3cb954722610)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_331f3cb954722610)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_331f3cb954722610)]
    #[bench::zero_run(args = (7usize), setup = setup_native_331f3cb954722610)]
    #[bench::space_run(args = (8usize), setup = setup_native_331f3cb954722610)]
    #[bench::newline_run(args = (9usize), setup = setup_native_331f3cb954722610)]
    #[bench::alternating(args = (10usize), setup = setup_native_331f3cb954722610)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_331f3cb954722610)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_331f3cb954722610)]
    fn native_331f3cb954722610(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_331f3cb954722610"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_331f3cb954722610(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_331F3CB954722610,
        GROUP_NAME,
        "count_rust_0_1_9_d_331f3cb954722610"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_331f3cb954722610)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_331f3cb954722610)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_331f3cb954722610)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_331f3cb954722610)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_331f3cb954722610)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_331f3cb954722610)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_331f3cb954722610)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_331f3cb954722610)]
    #[bench::space_run(args = (8usize), setup = setup_rust_331f3cb954722610)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_331f3cb954722610)]
    #[bench::alternating(args = (10usize), setup = setup_rust_331f3cb954722610)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_331f3cb954722610)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_331f3cb954722610)]
    fn rust_331f3cb954722610(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_331f3cb954722610"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_331f3cb954722610(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_331F3CB954722610,
        GROUP_NAME,
        "count_rust_0_1_9_d_331f3cb954722610"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_331f3cb954722610)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_331f3cb954722610)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_331f3cb954722610)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_331f3cb954722610)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_331f3cb954722610)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_331f3cb954722610)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_331f3cb954722610)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_331f3cb954722610)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_331f3cb954722610)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_331f3cb954722610)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_331f3cb954722610)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_331f3cb954722610)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_331f3cb954722610)]
    fn reference_331f3cb954722610(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_331f3cb954722610"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a86a4cb4cefbb41b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A86A4CB4CEFBB41B,
        GROUP_NAME,
        "count_javascript_1_6_d_a86a4cb4cefbb41b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a86a4cb4cefbb41b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a86a4cb4cefbb41b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a86a4cb4cefbb41b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a86a4cb4cefbb41b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a86a4cb4cefbb41b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a86a4cb4cefbb41b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a86a4cb4cefbb41b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a86a4cb4cefbb41b)]
    #[bench::space_run(args = (8usize), setup = setup_native_a86a4cb4cefbb41b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a86a4cb4cefbb41b)]
    #[bench::alternating(args = (10usize), setup = setup_native_a86a4cb4cefbb41b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a86a4cb4cefbb41b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a86a4cb4cefbb41b)]
    fn native_a86a4cb4cefbb41b(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a86a4cb4cefbb41b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a86a4cb4cefbb41b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A86A4CB4CEFBB41B, GROUP_NAME, "count_rust_1_6_d_a86a4cb4cefbb41b")]
    #[bench::empty(args = (0usize), setup = setup_rust_a86a4cb4cefbb41b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a86a4cb4cefbb41b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a86a4cb4cefbb41b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a86a4cb4cefbb41b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a86a4cb4cefbb41b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a86a4cb4cefbb41b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a86a4cb4cefbb41b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a86a4cb4cefbb41b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a86a4cb4cefbb41b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a86a4cb4cefbb41b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a86a4cb4cefbb41b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a86a4cb4cefbb41b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a86a4cb4cefbb41b)]
    fn rust_a86a4cb4cefbb41b(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a86a4cb4cefbb41b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a86a4cb4cefbb41b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A86A4CB4CEFBB41B,
        GROUP_NAME,
        "count_rust_1_6_d_a86a4cb4cefbb41b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a86a4cb4cefbb41b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a86a4cb4cefbb41b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a86a4cb4cefbb41b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a86a4cb4cefbb41b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a86a4cb4cefbb41b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a86a4cb4cefbb41b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a86a4cb4cefbb41b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a86a4cb4cefbb41b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a86a4cb4cefbb41b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a86a4cb4cefbb41b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a86a4cb4cefbb41b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a86a4cb4cefbb41b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a86a4cb4cefbb41b)]
    fn reference_a86a4cb4cefbb41b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a86a4cb4cefbb41b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d86412cadff67592(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D86412CADFF67592,
        GROUP_NAME,
        "count_javascript_jsr_npm_d86412cadff67592"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d86412cadff67592)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d86412cadff67592)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d86412cadff67592)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d86412cadff67592)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d86412cadff67592)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d86412cadff67592)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d86412cadff67592)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d86412cadff67592)]
    #[bench::space_run(args = (8usize), setup = setup_native_d86412cadff67592)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d86412cadff67592)]
    #[bench::alternating(args = (10usize), setup = setup_native_d86412cadff67592)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d86412cadff67592)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d86412cadff67592)]
    fn native_d86412cadff67592(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d86412cadff67592"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d86412cadff67592(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D86412CADFF67592,
        GROUP_NAME,
        "count_rust_jsr_npm_d86412cadff67592"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d86412cadff67592)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d86412cadff67592)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d86412cadff67592)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d86412cadff67592)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d86412cadff67592)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d86412cadff67592)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d86412cadff67592)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d86412cadff67592)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d86412cadff67592)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d86412cadff67592)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d86412cadff67592)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d86412cadff67592)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d86412cadff67592)]
    fn rust_d86412cadff67592(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d86412cadff67592"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d86412cadff67592(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D86412CADFF67592,
        GROUP_NAME,
        "count_rust_jsr_npm_d86412cadff67592"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d86412cadff67592)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d86412cadff67592)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d86412cadff67592)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d86412cadff67592)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d86412cadff67592)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d86412cadff67592)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d86412cadff67592)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d86412cadff67592)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d86412cadff67592)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d86412cadff67592)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d86412cadff67592)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d86412cadff67592)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d86412cadff67592)]
    fn reference_d86412cadff67592(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d86412cadff67592"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8dfdb04851cbc175(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8DFDB04851CBC175,
        GROUP_NAME,
        "count_javascript_error_warning_d_d_8dfdb04851cbc175"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8dfdb04851cbc175)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8dfdb04851cbc175)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8dfdb04851cbc175)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8dfdb04851cbc175)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8dfdb04851cbc175)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8dfdb04851cbc175)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8dfdb04851cbc175)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8dfdb04851cbc175)]
    #[bench::space_run(args = (8usize), setup = setup_native_8dfdb04851cbc175)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8dfdb04851cbc175)]
    #[bench::alternating(args = (10usize), setup = setup_native_8dfdb04851cbc175)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8dfdb04851cbc175)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8dfdb04851cbc175)]
    fn native_8dfdb04851cbc175(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8dfdb04851cbc175"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8dfdb04851cbc175(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8DFDB04851CBC175,
        GROUP_NAME,
        "count_rust_error_warning_d_d_8dfdb04851cbc175"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8dfdb04851cbc175)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8dfdb04851cbc175)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8dfdb04851cbc175)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8dfdb04851cbc175)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8dfdb04851cbc175)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8dfdb04851cbc175)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8dfdb04851cbc175)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8dfdb04851cbc175)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8dfdb04851cbc175)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8dfdb04851cbc175)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8dfdb04851cbc175)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8dfdb04851cbc175)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8dfdb04851cbc175)]
    fn rust_8dfdb04851cbc175(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8dfdb04851cbc175"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8dfdb04851cbc175(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8DFDB04851CBC175,
        GROUP_NAME,
        "count_rust_error_warning_d_d_8dfdb04851cbc175"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8dfdb04851cbc175)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8dfdb04851cbc175)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8dfdb04851cbc175)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8dfdb04851cbc175)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8dfdb04851cbc175)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8dfdb04851cbc175)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8dfdb04851cbc175)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8dfdb04851cbc175)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8dfdb04851cbc175)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8dfdb04851cbc175)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8dfdb04851cbc175)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8dfdb04851cbc175)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8dfdb04851cbc175)]
    fn reference_8dfdb04851cbc175(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8dfdb04851cbc175"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d646c7addf462507(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D646C7ADDF462507,
        GROUP_NAME,
        "count_javascript_about_app_app_storage_d646c7addf462507"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d646c7addf462507)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d646c7addf462507)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d646c7addf462507)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d646c7addf462507)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d646c7addf462507)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d646c7addf462507)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d646c7addf462507)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d646c7addf462507)]
    #[bench::space_run(args = (8usize), setup = setup_native_d646c7addf462507)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d646c7addf462507)]
    #[bench::alternating(args = (10usize), setup = setup_native_d646c7addf462507)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d646c7addf462507)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d646c7addf462507)]
    fn native_d646c7addf462507(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d646c7addf462507"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d646c7addf462507(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D646C7ADDF462507,
        GROUP_NAME,
        "count_rust_about_app_app_storage_d646c7addf462507"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d646c7addf462507)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d646c7addf462507)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d646c7addf462507)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d646c7addf462507)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d646c7addf462507)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d646c7addf462507)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d646c7addf462507)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d646c7addf462507)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d646c7addf462507)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d646c7addf462507)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d646c7addf462507)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d646c7addf462507)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d646c7addf462507)]
    fn rust_d646c7addf462507(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d646c7addf462507"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d646c7addf462507(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D646C7ADDF462507,
        GROUP_NAME,
        "count_rust_about_app_app_storage_d646c7addf462507"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d646c7addf462507)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d646c7addf462507)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d646c7addf462507)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d646c7addf462507)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d646c7addf462507)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d646c7addf462507)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d646c7addf462507)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d646c7addf462507)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d646c7addf462507)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d646c7addf462507)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d646c7addf462507)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d646c7addf462507)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d646c7addf462507)]
    fn reference_d646c7addf462507(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d646c7addf462507"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d20ae6f4763d4797(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D20AE6F4763D4797,
        GROUP_NAME,
        "count_rust_github_gitlab_bitbucket_gist_d20ae6f4763d4797"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d20ae6f4763d4797)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d20ae6f4763d4797)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d20ae6f4763d4797)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d20ae6f4763d4797)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d20ae6f4763d4797)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d20ae6f4763d4797)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d20ae6f4763d4797)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d20ae6f4763d4797)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d20ae6f4763d4797)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d20ae6f4763d4797)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d20ae6f4763d4797)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d20ae6f4763d4797)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d20ae6f4763d4797)]
    fn rust_d20ae6f4763d4797(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d20ae6f4763d4797"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d20ae6f4763d4797(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D20AE6F4763D4797,
        GROUP_NAME,
        "count_rust_github_gitlab_bitbucket_gist_d20ae6f4763d4797"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d20ae6f4763d4797)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d20ae6f4763d4797)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d20ae6f4763d4797)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d20ae6f4763d4797)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d20ae6f4763d4797)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d20ae6f4763d4797)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d20ae6f4763d4797)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d20ae6f4763d4797)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d20ae6f4763d4797)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d20ae6f4763d4797)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d20ae6f4763d4797)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d20ae6f4763d4797)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d20ae6f4763d4797)]
    fn reference_d20ae6f4763d4797(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d20ae6f4763d4797"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7332c353f861f7f1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7332C353F861F7F1,
        GROUP_NAME,
        "count_javascript_bstack_b_b_exceeded_7332c353f861f7f1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7332c353f861f7f1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7332c353f861f7f1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7332c353f861f7f1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7332c353f861f7f1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7332c353f861f7f1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7332c353f861f7f1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7332c353f861f7f1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7332c353f861f7f1)]
    #[bench::space_run(args = (8usize), setup = setup_native_7332c353f861f7f1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7332c353f861f7f1)]
    #[bench::alternating(args = (10usize), setup = setup_native_7332c353f861f7f1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7332c353f861f7f1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7332c353f861f7f1)]
    fn native_7332c353f861f7f1(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7332c353f861f7f1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7332c353f861f7f1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7332C353F861F7F1,
        GROUP_NAME,
        "count_rust_bstack_b_b_exceeded_7332c353f861f7f1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7332c353f861f7f1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7332c353f861f7f1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7332c353f861f7f1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7332c353f861f7f1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7332c353f861f7f1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7332c353f861f7f1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7332c353f861f7f1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7332c353f861f7f1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7332c353f861f7f1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7332c353f861f7f1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7332c353f861f7f1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7332c353f861f7f1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7332c353f861f7f1)]
    fn rust_7332c353f861f7f1(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7332c353f861f7f1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7332c353f861f7f1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7332C353F861F7F1,
        GROUP_NAME,
        "count_rust_bstack_b_b_exceeded_7332c353f861f7f1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7332c353f861f7f1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7332c353f861f7f1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7332c353f861f7f1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7332c353f861f7f1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7332c353f861f7f1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7332c353f861f7f1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7332c353f861f7f1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7332c353f861f7f1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7332c353f861f7f1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7332c353f861f7f1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7332c353f861f7f1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7332c353f861f7f1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7332c353f861f7f1)]
    fn reference_7332c353f861f7f1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7332c353f861f7f1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_840ea07248116c2f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_840EA07248116C2F,
        GROUP_NAME,
        "count_javascript_btype_s_s_s_840ea07248116c2f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_840ea07248116c2f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_840ea07248116c2f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_840ea07248116c2f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_840ea07248116c2f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_840ea07248116c2f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_840ea07248116c2f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_840ea07248116c2f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_840ea07248116c2f)]
    #[bench::space_run(args = (8usize), setup = setup_native_840ea07248116c2f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_840ea07248116c2f)]
    #[bench::alternating(args = (10usize), setup = setup_native_840ea07248116c2f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_840ea07248116c2f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_840ea07248116c2f)]
    fn native_840ea07248116c2f(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_840ea07248116c2f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_840ea07248116c2f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_840EA07248116C2F,
        GROUP_NAME,
        "count_rust_btype_s_s_s_840ea07248116c2f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_840ea07248116c2f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_840ea07248116c2f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_840ea07248116c2f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_840ea07248116c2f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_840ea07248116c2f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_840ea07248116c2f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_840ea07248116c2f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_840ea07248116c2f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_840ea07248116c2f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_840ea07248116c2f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_840ea07248116c2f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_840ea07248116c2f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_840ea07248116c2f)]
    fn rust_840ea07248116c2f(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_840ea07248116c2f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_840ea07248116c2f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_840EA07248116C2F,
        GROUP_NAME,
        "count_rust_btype_s_s_s_840ea07248116c2f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_840ea07248116c2f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_840ea07248116c2f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_840ea07248116c2f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_840ea07248116c2f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_840ea07248116c2f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_840ea07248116c2f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_840ea07248116c2f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_840ea07248116c2f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_840ea07248116c2f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_840ea07248116c2f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_840ea07248116c2f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_840ea07248116c2f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_840ea07248116c2f)]
    fn reference_840ea07248116c2f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_840ea07248116c2f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9c9f4a29262d706e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9C9F4A29262D706E,
        GROUP_NAME,
        "count_javascript_bcontext_s_s_s_9c9f4a29262d706e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9c9f4a29262d706e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9c9f4a29262d706e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9c9f4a29262d706e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9c9f4a29262d706e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9c9f4a29262d706e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9c9f4a29262d706e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9c9f4a29262d706e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9c9f4a29262d706e)]
    #[bench::space_run(args = (8usize), setup = setup_native_9c9f4a29262d706e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9c9f4a29262d706e)]
    #[bench::alternating(args = (10usize), setup = setup_native_9c9f4a29262d706e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9c9f4a29262d706e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9c9f4a29262d706e)]
    fn native_9c9f4a29262d706e(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9c9f4a29262d706e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9c9f4a29262d706e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9C9F4A29262D706E,
        GROUP_NAME,
        "count_rust_bcontext_s_s_s_9c9f4a29262d706e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9c9f4a29262d706e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9c9f4a29262d706e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9c9f4a29262d706e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9c9f4a29262d706e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9c9f4a29262d706e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9c9f4a29262d706e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9c9f4a29262d706e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9c9f4a29262d706e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9c9f4a29262d706e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9c9f4a29262d706e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9c9f4a29262d706e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9c9f4a29262d706e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9c9f4a29262d706e)]
    fn rust_9c9f4a29262d706e(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9c9f4a29262d706e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9c9f4a29262d706e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9C9F4A29262D706E,
        GROUP_NAME,
        "count_rust_bcontext_s_s_s_9c9f4a29262d706e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9c9f4a29262d706e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9c9f4a29262d706e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9c9f4a29262d706e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9c9f4a29262d706e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9c9f4a29262d706e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9c9f4a29262d706e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9c9f4a29262d706e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9c9f4a29262d706e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9c9f4a29262d706e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9c9f4a29262d706e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9c9f4a29262d706e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9c9f4a29262d706e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9c9f4a29262d706e)]
    fn reference_9c9f4a29262d706e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9c9f4a29262d706e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ad5b098d299f6ce3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AD5B098D299F6CE3,
        GROUP_NAME,
        "count_javascript_bsrc_s_s_s_ad5b098d299f6ce3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ad5b098d299f6ce3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ad5b098d299f6ce3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ad5b098d299f6ce3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ad5b098d299f6ce3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ad5b098d299f6ce3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ad5b098d299f6ce3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ad5b098d299f6ce3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ad5b098d299f6ce3)]
    #[bench::space_run(args = (8usize), setup = setup_native_ad5b098d299f6ce3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ad5b098d299f6ce3)]
    #[bench::alternating(args = (10usize), setup = setup_native_ad5b098d299f6ce3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ad5b098d299f6ce3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ad5b098d299f6ce3)]
    fn native_ad5b098d299f6ce3(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ad5b098d299f6ce3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ad5b098d299f6ce3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AD5B098D299F6CE3,
        GROUP_NAME,
        "count_rust_bsrc_s_s_s_ad5b098d299f6ce3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ad5b098d299f6ce3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ad5b098d299f6ce3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ad5b098d299f6ce3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ad5b098d299f6ce3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ad5b098d299f6ce3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ad5b098d299f6ce3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ad5b098d299f6ce3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ad5b098d299f6ce3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ad5b098d299f6ce3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ad5b098d299f6ce3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ad5b098d299f6ce3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ad5b098d299f6ce3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ad5b098d299f6ce3)]
    fn rust_ad5b098d299f6ce3(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ad5b098d299f6ce3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ad5b098d299f6ce3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AD5B098D299F6CE3,
        GROUP_NAME,
        "count_rust_bsrc_s_s_s_ad5b098d299f6ce3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ad5b098d299f6ce3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ad5b098d299f6ce3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ad5b098d299f6ce3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ad5b098d299f6ce3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ad5b098d299f6ce3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ad5b098d299f6ce3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ad5b098d299f6ce3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ad5b098d299f6ce3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ad5b098d299f6ce3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ad5b098d299f6ce3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ad5b098d299f6ce3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ad5b098d299f6ce3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ad5b098d299f6ce3)]
    fn reference_ad5b098d299f6ce3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ad5b098d299f6ce3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bb5a2ee9f5e91fef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BB5A2EE9F5E91FEF,
        GROUP_NAME,
        "count_javascript_blang_s_s_s_bb5a2ee9f5e91fef"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bb5a2ee9f5e91fef)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bb5a2ee9f5e91fef)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bb5a2ee9f5e91fef)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bb5a2ee9f5e91fef)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bb5a2ee9f5e91fef)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bb5a2ee9f5e91fef)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bb5a2ee9f5e91fef)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bb5a2ee9f5e91fef)]
    #[bench::space_run(args = (8usize), setup = setup_native_bb5a2ee9f5e91fef)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bb5a2ee9f5e91fef)]
    #[bench::alternating(args = (10usize), setup = setup_native_bb5a2ee9f5e91fef)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bb5a2ee9f5e91fef)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bb5a2ee9f5e91fef)]
    fn native_bb5a2ee9f5e91fef(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bb5a2ee9f5e91fef"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bb5a2ee9f5e91fef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BB5A2EE9F5E91FEF,
        GROUP_NAME,
        "count_rust_blang_s_s_s_bb5a2ee9f5e91fef"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bb5a2ee9f5e91fef)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bb5a2ee9f5e91fef)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bb5a2ee9f5e91fef)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bb5a2ee9f5e91fef)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bb5a2ee9f5e91fef)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bb5a2ee9f5e91fef)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bb5a2ee9f5e91fef)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bb5a2ee9f5e91fef)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bb5a2ee9f5e91fef)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bb5a2ee9f5e91fef)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bb5a2ee9f5e91fef)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bb5a2ee9f5e91fef)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bb5a2ee9f5e91fef)]
    fn rust_bb5a2ee9f5e91fef(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bb5a2ee9f5e91fef"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bb5a2ee9f5e91fef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BB5A2EE9F5E91FEF,
        GROUP_NAME,
        "count_rust_blang_s_s_s_bb5a2ee9f5e91fef"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bb5a2ee9f5e91fef)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bb5a2ee9f5e91fef)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bb5a2ee9f5e91fef)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bb5a2ee9f5e91fef)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bb5a2ee9f5e91fef)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bb5a2ee9f5e91fef)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bb5a2ee9f5e91fef)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bb5a2ee9f5e91fef)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bb5a2ee9f5e91fef)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bb5a2ee9f5e91fef)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bb5a2ee9f5e91fef)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bb5a2ee9f5e91fef)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bb5a2ee9f5e91fef)]
    fn reference_bb5a2ee9f5e91fef(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bb5a2ee9f5e91fef"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8c61512b138fb3c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8C61512B138FB3C5,
        GROUP_NAME,
        "count_javascript_n_s_8c61512b138fb3c5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8c61512b138fb3c5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8c61512b138fb3c5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8c61512b138fb3c5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8c61512b138fb3c5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8c61512b138fb3c5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8c61512b138fb3c5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8c61512b138fb3c5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8c61512b138fb3c5)]
    #[bench::space_run(args = (8usize), setup = setup_native_8c61512b138fb3c5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8c61512b138fb3c5)]
    #[bench::alternating(args = (10usize), setup = setup_native_8c61512b138fb3c5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8c61512b138fb3c5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8c61512b138fb3c5)]
    fn native_8c61512b138fb3c5(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8c61512b138fb3c5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8c61512b138fb3c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8C61512B138FB3C5, GROUP_NAME, "count_rust_n_s_8c61512b138fb3c5")]
    #[bench::empty(args = (0usize), setup = setup_rust_8c61512b138fb3c5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8c61512b138fb3c5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8c61512b138fb3c5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8c61512b138fb3c5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8c61512b138fb3c5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8c61512b138fb3c5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8c61512b138fb3c5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8c61512b138fb3c5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8c61512b138fb3c5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8c61512b138fb3c5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8c61512b138fb3c5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8c61512b138fb3c5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8c61512b138fb3c5)]
    fn rust_8c61512b138fb3c5(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8c61512b138fb3c5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8c61512b138fb3c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8C61512B138FB3C5,
        GROUP_NAME,
        "count_rust_n_s_8c61512b138fb3c5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8c61512b138fb3c5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8c61512b138fb3c5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8c61512b138fb3c5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8c61512b138fb3c5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8c61512b138fb3c5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8c61512b138fb3c5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8c61512b138fb3c5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8c61512b138fb3c5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8c61512b138fb3c5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8c61512b138fb3c5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8c61512b138fb3c5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8c61512b138fb3c5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8c61512b138fb3c5)]
    fn reference_8c61512b138fb3c5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8c61512b138fb3c5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e550ef55aa51ec4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E550EF55AA51EC4F,
        GROUP_NAME,
        "count_javascript_worker_file_type_w_e550ef55aa51ec4f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e550ef55aa51ec4f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e550ef55aa51ec4f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e550ef55aa51ec4f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e550ef55aa51ec4f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e550ef55aa51ec4f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e550ef55aa51ec4f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e550ef55aa51ec4f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e550ef55aa51ec4f)]
    #[bench::space_run(args = (8usize), setup = setup_native_e550ef55aa51ec4f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e550ef55aa51ec4f)]
    #[bench::alternating(args = (10usize), setup = setup_native_e550ef55aa51ec4f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e550ef55aa51ec4f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e550ef55aa51ec4f)]
    fn native_e550ef55aa51ec4f(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e550ef55aa51ec4f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e550ef55aa51ec4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E550EF55AA51EC4F,
        GROUP_NAME,
        "count_rust_worker_file_type_w_e550ef55aa51ec4f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e550ef55aa51ec4f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e550ef55aa51ec4f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e550ef55aa51ec4f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e550ef55aa51ec4f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e550ef55aa51ec4f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e550ef55aa51ec4f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e550ef55aa51ec4f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e550ef55aa51ec4f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e550ef55aa51ec4f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e550ef55aa51ec4f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e550ef55aa51ec4f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e550ef55aa51ec4f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e550ef55aa51ec4f)]
    fn rust_e550ef55aa51ec4f(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e550ef55aa51ec4f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e550ef55aa51ec4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E550EF55AA51EC4F,
        GROUP_NAME,
        "count_rust_worker_file_type_w_e550ef55aa51ec4f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e550ef55aa51ec4f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e550ef55aa51ec4f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e550ef55aa51ec4f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e550ef55aa51ec4f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e550ef55aa51ec4f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e550ef55aa51ec4f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e550ef55aa51ec4f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e550ef55aa51ec4f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e550ef55aa51ec4f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e550ef55aa51ec4f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e550ef55aa51ec4f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e550ef55aa51ec4f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e550ef55aa51ec4f)]
    fn reference_e550ef55aa51ec4f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e550ef55aa51ec4f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1985620df00e4a35(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1985620DF00E4A35,
        GROUP_NAME,
        "count_javascript_html_proxy_inline_css_1985620df00e4a35"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1985620df00e4a35)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1985620df00e4a35)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1985620df00e4a35)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1985620df00e4a35)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1985620df00e4a35)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1985620df00e4a35)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1985620df00e4a35)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1985620df00e4a35)]
    #[bench::space_run(args = (8usize), setup = setup_native_1985620df00e4a35)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1985620df00e4a35)]
    #[bench::alternating(args = (10usize), setup = setup_native_1985620df00e4a35)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1985620df00e4a35)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1985620df00e4a35)]
    fn native_1985620df00e4a35(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1985620df00e4a35"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1985620df00e4a35(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1985620DF00E4A35,
        GROUP_NAME,
        "count_rust_html_proxy_inline_css_1985620df00e4a35"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1985620df00e4a35)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1985620df00e4a35)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1985620df00e4a35)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1985620df00e4a35)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1985620df00e4a35)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1985620df00e4a35)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1985620df00e4a35)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1985620df00e4a35)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1985620df00e4a35)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1985620df00e4a35)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1985620df00e4a35)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1985620df00e4a35)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1985620df00e4a35)]
    fn rust_1985620df00e4a35(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1985620df00e4a35"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1985620df00e4a35(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1985620DF00E4A35,
        GROUP_NAME,
        "count_rust_html_proxy_inline_css_1985620df00e4a35"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1985620df00e4a35)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1985620df00e4a35)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1985620df00e4a35)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1985620df00e4a35)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1985620df00e4a35)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1985620df00e4a35)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1985620df00e4a35)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1985620df00e4a35)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1985620df00e4a35)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1985620df00e4a35)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1985620df00e4a35)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1985620df00e4a35)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1985620df00e4a35)]
    fn reference_1985620df00e4a35(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1985620df00e4a35"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_376c667c80418066(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_376C667C80418066,
        GROUP_NAME,
        "count_rust_p_alpha_p_n_376c667c80418066"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_376c667c80418066)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_376c667c80418066)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_376c667c80418066)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_376c667c80418066)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_376c667c80418066)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_376c667c80418066)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_376c667c80418066)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_376c667c80418066)]
    #[bench::space_run(args = (8usize), setup = setup_rust_376c667c80418066)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_376c667c80418066)]
    #[bench::alternating(args = (10usize), setup = setup_rust_376c667c80418066)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_376c667c80418066)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_376c667c80418066)]
    fn rust_376c667c80418066(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_376c667c80418066"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_376c667c80418066(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_376C667C80418066,
        GROUP_NAME,
        "count_rust_p_alpha_p_n_376c667c80418066"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_376c667c80418066)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_376c667c80418066)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_376c667c80418066)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_376c667c80418066)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_376c667c80418066)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_376c667c80418066)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_376c667c80418066)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_376c667c80418066)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_376c667c80418066)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_376c667c80418066)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_376c667c80418066)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_376c667c80418066)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_376c667c80418066)]
    fn reference_376c667c80418066(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_376c667c80418066"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e4ab619f4042daac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E4AB619F4042DAAC,
        GROUP_NAME,
        "count_javascript_d_p_alpha_p_e4ab619f4042daac"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e4ab619f4042daac)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e4ab619f4042daac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e4ab619f4042daac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e4ab619f4042daac)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e4ab619f4042daac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e4ab619f4042daac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e4ab619f4042daac)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e4ab619f4042daac)]
    #[bench::space_run(args = (8usize), setup = setup_native_e4ab619f4042daac)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e4ab619f4042daac)]
    #[bench::alternating(args = (10usize), setup = setup_native_e4ab619f4042daac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e4ab619f4042daac)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e4ab619f4042daac)]
    fn native_e4ab619f4042daac(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e4ab619f4042daac"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e4ab619f4042daac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E4AB619F4042DAAC,
        GROUP_NAME,
        "count_rust_d_p_alpha_p_e4ab619f4042daac"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e4ab619f4042daac)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e4ab619f4042daac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e4ab619f4042daac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e4ab619f4042daac)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e4ab619f4042daac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e4ab619f4042daac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e4ab619f4042daac)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e4ab619f4042daac)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e4ab619f4042daac)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e4ab619f4042daac)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e4ab619f4042daac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e4ab619f4042daac)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e4ab619f4042daac)]
    fn rust_e4ab619f4042daac(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e4ab619f4042daac"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e4ab619f4042daac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E4AB619F4042DAAC,
        GROUP_NAME,
        "count_rust_d_p_alpha_p_e4ab619f4042daac"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e4ab619f4042daac)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e4ab619f4042daac)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e4ab619f4042daac)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e4ab619f4042daac)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e4ab619f4042daac)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e4ab619f4042daac)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e4ab619f4042daac)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e4ab619f4042daac)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e4ab619f4042daac)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e4ab619f4042daac)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e4ab619f4042daac)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e4ab619f4042daac)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e4ab619f4042daac)]
    fn reference_e4ab619f4042daac(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e4ab619f4042daac"
        );
        std::hint::black_box(result)
    }
    fn setup_native_459304a306ea1cee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_459304A306EA1CEE,
        GROUP_NAME,
        "count_javascript_html_htm_json_459304a306ea1cee"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_459304a306ea1cee)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_459304a306ea1cee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_459304a306ea1cee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_459304a306ea1cee)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_459304a306ea1cee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_459304a306ea1cee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_459304a306ea1cee)]
    #[bench::zero_run(args = (7usize), setup = setup_native_459304a306ea1cee)]
    #[bench::space_run(args = (8usize), setup = setup_native_459304a306ea1cee)]
    #[bench::newline_run(args = (9usize), setup = setup_native_459304a306ea1cee)]
    #[bench::alternating(args = (10usize), setup = setup_native_459304a306ea1cee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_459304a306ea1cee)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_459304a306ea1cee)]
    fn native_459304a306ea1cee(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_459304a306ea1cee"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_459304a306ea1cee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_459304A306EA1CEE,
        GROUP_NAME,
        "count_rust_html_htm_json_459304a306ea1cee"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_459304a306ea1cee)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_459304a306ea1cee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_459304a306ea1cee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_459304a306ea1cee)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_459304a306ea1cee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_459304a306ea1cee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_459304a306ea1cee)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_459304a306ea1cee)]
    #[bench::space_run(args = (8usize), setup = setup_rust_459304a306ea1cee)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_459304a306ea1cee)]
    #[bench::alternating(args = (10usize), setup = setup_rust_459304a306ea1cee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_459304a306ea1cee)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_459304a306ea1cee)]
    fn rust_459304a306ea1cee(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_459304a306ea1cee"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_459304a306ea1cee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_459304A306EA1CEE,
        GROUP_NAME,
        "count_rust_html_htm_json_459304a306ea1cee"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_459304a306ea1cee)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_459304a306ea1cee)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_459304a306ea1cee)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_459304a306ea1cee)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_459304a306ea1cee)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_459304a306ea1cee)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_459304a306ea1cee)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_459304a306ea1cee)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_459304a306ea1cee)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_459304a306ea1cee)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_459304a306ea1cee)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_459304a306ea1cee)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_459304a306ea1cee)]
    fn reference_459304a306ea1cee(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_459304a306ea1cee"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5f801e48258f4a78(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5F801E48258F4A78,
        GROUP_NAME,
        "count_javascript_astro_config_mjs_mts_5f801e48258f4a78"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5f801e48258f4a78)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5f801e48258f4a78)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5f801e48258f4a78)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5f801e48258f4a78)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5f801e48258f4a78)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5f801e48258f4a78)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5f801e48258f4a78)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5f801e48258f4a78)]
    #[bench::space_run(args = (8usize), setup = setup_native_5f801e48258f4a78)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5f801e48258f4a78)]
    #[bench::alternating(args = (10usize), setup = setup_native_5f801e48258f4a78)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5f801e48258f4a78)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5f801e48258f4a78)]
    fn native_5f801e48258f4a78(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5f801e48258f4a78"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5f801e48258f4a78(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5F801E48258F4A78,
        GROUP_NAME,
        "count_rust_astro_config_mjs_mts_5f801e48258f4a78"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5f801e48258f4a78)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5f801e48258f4a78)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5f801e48258f4a78)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5f801e48258f4a78)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5f801e48258f4a78)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5f801e48258f4a78)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5f801e48258f4a78)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5f801e48258f4a78)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5f801e48258f4a78)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5f801e48258f4a78)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5f801e48258f4a78)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5f801e48258f4a78)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5f801e48258f4a78)]
    fn rust_5f801e48258f4a78(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5f801e48258f4a78"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5f801e48258f4a78(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5F801E48258F4A78,
        GROUP_NAME,
        "count_rust_astro_config_mjs_mts_5f801e48258f4a78"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5f801e48258f4a78)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5f801e48258f4a78)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5f801e48258f4a78)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5f801e48258f4a78)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5f801e48258f4a78)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5f801e48258f4a78)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5f801e48258f4a78)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5f801e48258f4a78)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5f801e48258f4a78)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5f801e48258f4a78)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5f801e48258f4a78)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5f801e48258f4a78)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5f801e48258f4a78)]
    fn reference_5f801e48258f4a78(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5f801e48258f4a78"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bb9bc480ffdc197f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BB9BC480FFDC197F,
        GROUP_NAME,
        "count_javascript_from_s_s_s_bb9bc480ffdc197f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bb9bc480ffdc197f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bb9bc480ffdc197f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bb9bc480ffdc197f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bb9bc480ffdc197f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bb9bc480ffdc197f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bb9bc480ffdc197f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bb9bc480ffdc197f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bb9bc480ffdc197f)]
    #[bench::space_run(args = (8usize), setup = setup_native_bb9bc480ffdc197f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bb9bc480ffdc197f)]
    #[bench::alternating(args = (10usize), setup = setup_native_bb9bc480ffdc197f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bb9bc480ffdc197f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bb9bc480ffdc197f)]
    fn native_bb9bc480ffdc197f(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bb9bc480ffdc197f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bb9bc480ffdc197f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BB9BC480FFDC197F,
        GROUP_NAME,
        "count_rust_from_s_s_s_bb9bc480ffdc197f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bb9bc480ffdc197f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bb9bc480ffdc197f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bb9bc480ffdc197f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bb9bc480ffdc197f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bb9bc480ffdc197f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bb9bc480ffdc197f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bb9bc480ffdc197f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bb9bc480ffdc197f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bb9bc480ffdc197f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bb9bc480ffdc197f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bb9bc480ffdc197f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bb9bc480ffdc197f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bb9bc480ffdc197f)]
    fn rust_bb9bc480ffdc197f(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bb9bc480ffdc197f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bb9bc480ffdc197f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BB9BC480FFDC197F,
        GROUP_NAME,
        "count_rust_from_s_s_s_bb9bc480ffdc197f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bb9bc480ffdc197f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bb9bc480ffdc197f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bb9bc480ffdc197f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bb9bc480ffdc197f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bb9bc480ffdc197f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bb9bc480ffdc197f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bb9bc480ffdc197f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bb9bc480ffdc197f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bb9bc480ffdc197f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bb9bc480ffdc197f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bb9bc480ffdc197f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bb9bc480ffdc197f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bb9bc480ffdc197f)]
    fn reference_bb9bc480ffdc197f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bb9bc480ffdc197f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0056c63c4afaac7b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0056C63C4AFAAC7B,
        GROUP_NAME,
        "count_rust_pattern_0056c63c4afaac7b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0056c63c4afaac7b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0056c63c4afaac7b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0056c63c4afaac7b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0056c63c4afaac7b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0056c63c4afaac7b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0056c63c4afaac7b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0056c63c4afaac7b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0056c63c4afaac7b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0056c63c4afaac7b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0056c63c4afaac7b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0056c63c4afaac7b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0056c63c4afaac7b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0056c63c4afaac7b)]
    fn rust_0056c63c4afaac7b(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0056c63c4afaac7b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0056c63c4afaac7b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0056C63C4AFAAC7B,
        GROUP_NAME,
        "count_rust_pattern_0056c63c4afaac7b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0056c63c4afaac7b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0056c63c4afaac7b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0056c63c4afaac7b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0056c63c4afaac7b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0056c63c4afaac7b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0056c63c4afaac7b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0056c63c4afaac7b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0056c63c4afaac7b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0056c63c4afaac7b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0056c63c4afaac7b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0056c63c4afaac7b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0056c63c4afaac7b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0056c63c4afaac7b)]
    fn reference_0056c63c4afaac7b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0056c63c4afaac7b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_04d69789b7330abb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_04D69789B7330ABB,
        GROUP_NAME,
        "count_javascript_tgz_tar_gz_tar_04d69789b7330abb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_04d69789b7330abb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_04d69789b7330abb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_04d69789b7330abb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_04d69789b7330abb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_04d69789b7330abb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_04d69789b7330abb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_04d69789b7330abb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_04d69789b7330abb)]
    #[bench::space_run(args = (8usize), setup = setup_native_04d69789b7330abb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_04d69789b7330abb)]
    #[bench::alternating(args = (10usize), setup = setup_native_04d69789b7330abb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_04d69789b7330abb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_04d69789b7330abb)]
    fn native_04d69789b7330abb(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_04d69789b7330abb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_04d69789b7330abb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_04D69789B7330ABB,
        GROUP_NAME,
        "count_rust_tgz_tar_gz_tar_04d69789b7330abb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_04d69789b7330abb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_04d69789b7330abb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_04d69789b7330abb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_04d69789b7330abb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_04d69789b7330abb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_04d69789b7330abb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_04d69789b7330abb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_04d69789b7330abb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_04d69789b7330abb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_04d69789b7330abb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_04d69789b7330abb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_04d69789b7330abb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_04d69789b7330abb)]
    fn rust_04d69789b7330abb(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_04d69789b7330abb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_04d69789b7330abb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_04D69789B7330ABB,
        GROUP_NAME,
        "count_rust_tgz_tar_gz_tar_04d69789b7330abb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_04d69789b7330abb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_04d69789b7330abb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_04d69789b7330abb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_04d69789b7330abb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_04d69789b7330abb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_04d69789b7330abb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_04d69789b7330abb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_04d69789b7330abb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_04d69789b7330abb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_04d69789b7330abb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_04d69789b7330abb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_04d69789b7330abb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_04d69789b7330abb)]
    fn reference_04d69789b7330abb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_04d69789b7330abb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0d0c9ce02c339dbc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0D0C9CE02C339DBC,
        GROUP_NAME,
        "count_javascript_r_n_s_n_0d0c9ce02c339dbc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0d0c9ce02c339dbc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0d0c9ce02c339dbc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0d0c9ce02c339dbc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0d0c9ce02c339dbc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0d0c9ce02c339dbc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0d0c9ce02c339dbc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0d0c9ce02c339dbc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0d0c9ce02c339dbc)]
    #[bench::space_run(args = (8usize), setup = setup_native_0d0c9ce02c339dbc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0d0c9ce02c339dbc)]
    #[bench::alternating(args = (10usize), setup = setup_native_0d0c9ce02c339dbc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0d0c9ce02c339dbc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0d0c9ce02c339dbc)]
    fn native_0d0c9ce02c339dbc(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0d0c9ce02c339dbc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0d0c9ce02c339dbc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0D0C9CE02C339DBC,
        GROUP_NAME,
        "count_rust_r_n_s_n_0d0c9ce02c339dbc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0d0c9ce02c339dbc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0d0c9ce02c339dbc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0d0c9ce02c339dbc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0d0c9ce02c339dbc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0d0c9ce02c339dbc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0d0c9ce02c339dbc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0d0c9ce02c339dbc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0d0c9ce02c339dbc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0d0c9ce02c339dbc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0d0c9ce02c339dbc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0d0c9ce02c339dbc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0d0c9ce02c339dbc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0d0c9ce02c339dbc)]
    fn rust_0d0c9ce02c339dbc(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0d0c9ce02c339dbc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0d0c9ce02c339dbc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0D0C9CE02C339DBC,
        GROUP_NAME,
        "count_rust_r_n_s_n_0d0c9ce02c339dbc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0d0c9ce02c339dbc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0d0c9ce02c339dbc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0d0c9ce02c339dbc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0d0c9ce02c339dbc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0d0c9ce02c339dbc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0d0c9ce02c339dbc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0d0c9ce02c339dbc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0d0c9ce02c339dbc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0d0c9ce02c339dbc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0d0c9ce02c339dbc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0d0c9ce02c339dbc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0d0c9ce02c339dbc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0d0c9ce02c339dbc)]
    fn reference_0d0c9ce02c339dbc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0d0c9ce02c339dbc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1d3b0f1aeacfaf3e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1D3B0F1AEACFAF3E,
        GROUP_NAME,
        "count_javascript_w_1d3b0f1aeacfaf3e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1d3b0f1aeacfaf3e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1d3b0f1aeacfaf3e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1d3b0f1aeacfaf3e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1d3b0f1aeacfaf3e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1d3b0f1aeacfaf3e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1d3b0f1aeacfaf3e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1d3b0f1aeacfaf3e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1d3b0f1aeacfaf3e)]
    #[bench::space_run(args = (8usize), setup = setup_native_1d3b0f1aeacfaf3e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1d3b0f1aeacfaf3e)]
    #[bench::alternating(args = (10usize), setup = setup_native_1d3b0f1aeacfaf3e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1d3b0f1aeacfaf3e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1d3b0f1aeacfaf3e)]
    fn native_1d3b0f1aeacfaf3e(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1d3b0f1aeacfaf3e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1d3b0f1aeacfaf3e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1D3B0F1AEACFAF3E, GROUP_NAME, "count_rust_w_1d3b0f1aeacfaf3e")]
    #[bench::empty(args = (0usize), setup = setup_rust_1d3b0f1aeacfaf3e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1d3b0f1aeacfaf3e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1d3b0f1aeacfaf3e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1d3b0f1aeacfaf3e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1d3b0f1aeacfaf3e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1d3b0f1aeacfaf3e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1d3b0f1aeacfaf3e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1d3b0f1aeacfaf3e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1d3b0f1aeacfaf3e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1d3b0f1aeacfaf3e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1d3b0f1aeacfaf3e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1d3b0f1aeacfaf3e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1d3b0f1aeacfaf3e)]
    fn rust_1d3b0f1aeacfaf3e(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1d3b0f1aeacfaf3e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1d3b0f1aeacfaf3e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1D3B0F1AEACFAF3E,
        GROUP_NAME,
        "count_rust_w_1d3b0f1aeacfaf3e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1d3b0f1aeacfaf3e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1d3b0f1aeacfaf3e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1d3b0f1aeacfaf3e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1d3b0f1aeacfaf3e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1d3b0f1aeacfaf3e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1d3b0f1aeacfaf3e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1d3b0f1aeacfaf3e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1d3b0f1aeacfaf3e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1d3b0f1aeacfaf3e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1d3b0f1aeacfaf3e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1d3b0f1aeacfaf3e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1d3b0f1aeacfaf3e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1d3b0f1aeacfaf3e)]
    fn reference_1d3b0f1aeacfaf3e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1d3b0f1aeacfaf3e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ad0ab3ebecefded1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AD0AB3EBECEFDED1,
        GROUP_NAME,
        "count_javascript_s_experimental_package_map_ad0ab3ebecefded1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ad0ab3ebecefded1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ad0ab3ebecefded1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ad0ab3ebecefded1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ad0ab3ebecefded1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ad0ab3ebecefded1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ad0ab3ebecefded1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ad0ab3ebecefded1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ad0ab3ebecefded1)]
    #[bench::space_run(args = (8usize), setup = setup_native_ad0ab3ebecefded1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ad0ab3ebecefded1)]
    #[bench::alternating(args = (10usize), setup = setup_native_ad0ab3ebecefded1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ad0ab3ebecefded1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ad0ab3ebecefded1)]
    fn native_ad0ab3ebecefded1(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ad0ab3ebecefded1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ad0ab3ebecefded1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AD0AB3EBECEFDED1,
        GROUP_NAME,
        "count_rust_s_experimental_package_map_ad0ab3ebecefded1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ad0ab3ebecefded1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ad0ab3ebecefded1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ad0ab3ebecefded1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ad0ab3ebecefded1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ad0ab3ebecefded1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ad0ab3ebecefded1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ad0ab3ebecefded1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ad0ab3ebecefded1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ad0ab3ebecefded1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ad0ab3ebecefded1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ad0ab3ebecefded1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ad0ab3ebecefded1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ad0ab3ebecefded1)]
    fn rust_ad0ab3ebecefded1(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ad0ab3ebecefded1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ad0ab3ebecefded1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AD0AB3EBECEFDED1,
        GROUP_NAME,
        "count_rust_s_experimental_package_map_ad0ab3ebecefded1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ad0ab3ebecefded1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ad0ab3ebecefded1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ad0ab3ebecefded1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ad0ab3ebecefded1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ad0ab3ebecefded1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ad0ab3ebecefded1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ad0ab3ebecefded1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ad0ab3ebecefded1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ad0ab3ebecefded1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ad0ab3ebecefded1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ad0ab3ebecefded1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ad0ab3ebecefded1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ad0ab3ebecefded1)]
    fn reference_ad0ab3ebecefded1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ad0ab3ebecefded1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4e64e569df230a20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4E64E569DF230A20,
        GROUP_NAME,
        "count_javascript_s_s_d_d_4e64e569df230a20"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4e64e569df230a20)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4e64e569df230a20)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4e64e569df230a20)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4e64e569df230a20)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4e64e569df230a20)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4e64e569df230a20)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4e64e569df230a20)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4e64e569df230a20)]
    #[bench::space_run(args = (8usize), setup = setup_native_4e64e569df230a20)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4e64e569df230a20)]
    #[bench::alternating(args = (10usize), setup = setup_native_4e64e569df230a20)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4e64e569df230a20)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4e64e569df230a20)]
    fn native_4e64e569df230a20(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4e64e569df230a20"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4e64e569df230a20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4E64E569DF230A20,
        GROUP_NAME,
        "count_rust_s_s_d_d_4e64e569df230a20"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4e64e569df230a20)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4e64e569df230a20)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4e64e569df230a20)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4e64e569df230a20)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4e64e569df230a20)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4e64e569df230a20)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4e64e569df230a20)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4e64e569df230a20)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4e64e569df230a20)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4e64e569df230a20)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4e64e569df230a20)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4e64e569df230a20)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4e64e569df230a20)]
    fn rust_4e64e569df230a20(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4e64e569df230a20"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4e64e569df230a20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4E64E569DF230A20,
        GROUP_NAME,
        "count_rust_s_s_d_d_4e64e569df230a20"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4e64e569df230a20)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4e64e569df230a20)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4e64e569df230a20)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4e64e569df230a20)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4e64e569df230a20)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4e64e569df230a20)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4e64e569df230a20)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4e64e569df230a20)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4e64e569df230a20)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4e64e569df230a20)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4e64e569df230a20)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4e64e569df230a20)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4e64e569df230a20)]
    fn reference_4e64e569df230a20(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4e64e569df230a20"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e501f267530451c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E501F267530451C3,
        GROUP_NAME,
        "count_javascript_s_s_d_d_e501f267530451c3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e501f267530451c3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e501f267530451c3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e501f267530451c3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e501f267530451c3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e501f267530451c3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e501f267530451c3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e501f267530451c3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e501f267530451c3)]
    #[bench::space_run(args = (8usize), setup = setup_native_e501f267530451c3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e501f267530451c3)]
    #[bench::alternating(args = (10usize), setup = setup_native_e501f267530451c3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e501f267530451c3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e501f267530451c3)]
    fn native_e501f267530451c3(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e501f267530451c3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e501f267530451c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E501F267530451C3,
        GROUP_NAME,
        "count_rust_s_s_d_d_e501f267530451c3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e501f267530451c3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e501f267530451c3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e501f267530451c3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e501f267530451c3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e501f267530451c3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e501f267530451c3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e501f267530451c3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e501f267530451c3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e501f267530451c3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e501f267530451c3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e501f267530451c3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e501f267530451c3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e501f267530451c3)]
    fn rust_e501f267530451c3(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e501f267530451c3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e501f267530451c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E501F267530451C3,
        GROUP_NAME,
        "count_rust_s_s_d_d_e501f267530451c3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e501f267530451c3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e501f267530451c3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e501f267530451c3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e501f267530451c3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e501f267530451c3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e501f267530451c3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e501f267530451c3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e501f267530451c3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e501f267530451c3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e501f267530451c3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e501f267530451c3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e501f267530451c3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e501f267530451c3)]
    fn reference_e501f267530451c3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e501f267530451c3"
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
                criterion::BenchmarkId::new(RUST_EB1618DBBEC738A2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eb1618dbbec738a2(regime);
                    bencher.iter(|| rust_eb1618dbbec738a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EB1618DBBEC738A2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eb1618dbbec738a2(regime);
                    bencher.iter(|| reference_eb1618dbbec738a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EE546FE82CB34FF8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ee546fe82cb34ff8(regime);
                    bencher.iter(|| native_ee546fe82cb34ff8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EE546FE82CB34FF8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ee546fe82cb34ff8(regime);
                    bencher.iter(|| rust_ee546fe82cb34ff8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EE546FE82CB34FF8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ee546fe82cb34ff8(regime);
                    bencher.iter(|| reference_ee546fe82cb34ff8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F8B11617CBC13436.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f8b11617cbc13436(regime);
                    bencher.iter(|| native_f8b11617cbc13436(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F8B11617CBC13436.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f8b11617cbc13436(regime);
                    bencher.iter(|| rust_f8b11617cbc13436(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F8B11617CBC13436.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f8b11617cbc13436(regime);
                    bencher.iter(|| reference_f8b11617cbc13436(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_975CCD9323AAB95F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_975ccd9323aab95f(regime);
                    bencher.iter(|| native_975ccd9323aab95f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_975CCD9323AAB95F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_975ccd9323aab95f(regime);
                    bencher.iter(|| rust_975ccd9323aab95f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_975CCD9323AAB95F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_975ccd9323aab95f(regime);
                    bencher.iter(|| reference_975ccd9323aab95f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C5F631D55600AB5C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c5f631d55600ab5c(regime);
                    bencher.iter(|| native_c5f631d55600ab5c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C5F631D55600AB5C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c5f631d55600ab5c(regime);
                    bencher.iter(|| rust_c5f631d55600ab5c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C5F631D55600AB5C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c5f631d55600ab5c(regime);
                    bencher.iter(|| reference_c5f631d55600ab5c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ADD1E360498E7236.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_add1e360498e7236(regime);
                    bencher.iter(|| native_add1e360498e7236(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ADD1E360498E7236.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_add1e360498e7236(regime);
                    bencher.iter(|| rust_add1e360498e7236(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ADD1E360498E7236.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_add1e360498e7236(regime);
                    bencher.iter(|| reference_add1e360498e7236(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_331F3CB954722610.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_331f3cb954722610(regime);
                    bencher.iter(|| native_331f3cb954722610(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_331F3CB954722610.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_331f3cb954722610(regime);
                    bencher.iter(|| rust_331f3cb954722610(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_331F3CB954722610.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_331f3cb954722610(regime);
                    bencher.iter(|| reference_331f3cb954722610(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A86A4CB4CEFBB41B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a86a4cb4cefbb41b(regime);
                    bencher.iter(|| native_a86a4cb4cefbb41b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A86A4CB4CEFBB41B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a86a4cb4cefbb41b(regime);
                    bencher.iter(|| rust_a86a4cb4cefbb41b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A86A4CB4CEFBB41B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a86a4cb4cefbb41b(regime);
                    bencher.iter(|| reference_a86a4cb4cefbb41b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D86412CADFF67592.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d86412cadff67592(regime);
                    bencher.iter(|| native_d86412cadff67592(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D86412CADFF67592.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d86412cadff67592(regime);
                    bencher.iter(|| rust_d86412cadff67592(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D86412CADFF67592.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d86412cadff67592(regime);
                    bencher.iter(|| reference_d86412cadff67592(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8DFDB04851CBC175.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8dfdb04851cbc175(regime);
                    bencher.iter(|| native_8dfdb04851cbc175(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8DFDB04851CBC175.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8dfdb04851cbc175(regime);
                    bencher.iter(|| rust_8dfdb04851cbc175(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8DFDB04851CBC175.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8dfdb04851cbc175(regime);
                    bencher.iter(|| reference_8dfdb04851cbc175(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D646C7ADDF462507.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d646c7addf462507(regime);
                    bencher.iter(|| native_d646c7addf462507(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D646C7ADDF462507.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d646c7addf462507(regime);
                    bencher.iter(|| rust_d646c7addf462507(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D646C7ADDF462507.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d646c7addf462507(regime);
                    bencher.iter(|| reference_d646c7addf462507(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D20AE6F4763D4797.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d20ae6f4763d4797(regime);
                    bencher.iter(|| rust_d20ae6f4763d4797(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D20AE6F4763D4797.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d20ae6f4763d4797(regime);
                    bencher.iter(|| reference_d20ae6f4763d4797(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7332C353F861F7F1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7332c353f861f7f1(regime);
                    bencher.iter(|| native_7332c353f861f7f1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7332C353F861F7F1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7332c353f861f7f1(regime);
                    bencher.iter(|| rust_7332c353f861f7f1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7332C353F861F7F1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7332c353f861f7f1(regime);
                    bencher.iter(|| reference_7332c353f861f7f1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_840EA07248116C2F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_840ea07248116c2f(regime);
                    bencher.iter(|| native_840ea07248116c2f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_840EA07248116C2F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_840ea07248116c2f(regime);
                    bencher.iter(|| rust_840ea07248116c2f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_840EA07248116C2F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_840ea07248116c2f(regime);
                    bencher.iter(|| reference_840ea07248116c2f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9C9F4A29262D706E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9c9f4a29262d706e(regime);
                    bencher.iter(|| native_9c9f4a29262d706e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9C9F4A29262D706E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9c9f4a29262d706e(regime);
                    bencher.iter(|| rust_9c9f4a29262d706e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9C9F4A29262D706E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9c9f4a29262d706e(regime);
                    bencher.iter(|| reference_9c9f4a29262d706e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AD5B098D299F6CE3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ad5b098d299f6ce3(regime);
                    bencher.iter(|| native_ad5b098d299f6ce3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AD5B098D299F6CE3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ad5b098d299f6ce3(regime);
                    bencher.iter(|| rust_ad5b098d299f6ce3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AD5B098D299F6CE3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ad5b098d299f6ce3(regime);
                    bencher.iter(|| reference_ad5b098d299f6ce3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BB5A2EE9F5E91FEF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bb5a2ee9f5e91fef(regime);
                    bencher.iter(|| native_bb5a2ee9f5e91fef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BB5A2EE9F5E91FEF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bb5a2ee9f5e91fef(regime);
                    bencher.iter(|| rust_bb5a2ee9f5e91fef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BB5A2EE9F5E91FEF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bb5a2ee9f5e91fef(regime);
                    bencher.iter(|| reference_bb5a2ee9f5e91fef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8C61512B138FB3C5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8c61512b138fb3c5(regime);
                    bencher.iter(|| native_8c61512b138fb3c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8C61512B138FB3C5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8c61512b138fb3c5(regime);
                    bencher.iter(|| rust_8c61512b138fb3c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8C61512B138FB3C5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8c61512b138fb3c5(regime);
                    bencher.iter(|| reference_8c61512b138fb3c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E550EF55AA51EC4F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e550ef55aa51ec4f(regime);
                    bencher.iter(|| native_e550ef55aa51ec4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E550EF55AA51EC4F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e550ef55aa51ec4f(regime);
                    bencher.iter(|| rust_e550ef55aa51ec4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E550EF55AA51EC4F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e550ef55aa51ec4f(regime);
                    bencher.iter(|| reference_e550ef55aa51ec4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1985620DF00E4A35.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1985620df00e4a35(regime);
                    bencher.iter(|| native_1985620df00e4a35(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1985620DF00E4A35.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1985620df00e4a35(regime);
                    bencher.iter(|| rust_1985620df00e4a35(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1985620DF00E4A35.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1985620df00e4a35(regime);
                    bencher.iter(|| reference_1985620df00e4a35(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_376C667C80418066.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_376c667c80418066(regime);
                    bencher.iter(|| rust_376c667c80418066(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_376C667C80418066.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_376c667c80418066(regime);
                    bencher.iter(|| reference_376c667c80418066(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E4AB619F4042DAAC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e4ab619f4042daac(regime);
                    bencher.iter(|| native_e4ab619f4042daac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E4AB619F4042DAAC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e4ab619f4042daac(regime);
                    bencher.iter(|| rust_e4ab619f4042daac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E4AB619F4042DAAC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e4ab619f4042daac(regime);
                    bencher.iter(|| reference_e4ab619f4042daac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_459304A306EA1CEE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_459304a306ea1cee(regime);
                    bencher.iter(|| native_459304a306ea1cee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_459304A306EA1CEE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_459304a306ea1cee(regime);
                    bencher.iter(|| rust_459304a306ea1cee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_459304A306EA1CEE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_459304a306ea1cee(regime);
                    bencher.iter(|| reference_459304a306ea1cee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5F801E48258F4A78.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5f801e48258f4a78(regime);
                    bencher.iter(|| native_5f801e48258f4a78(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5F801E48258F4A78.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5f801e48258f4a78(regime);
                    bencher.iter(|| rust_5f801e48258f4a78(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5F801E48258F4A78.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5f801e48258f4a78(regime);
                    bencher.iter(|| reference_5f801e48258f4a78(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BB9BC480FFDC197F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bb9bc480ffdc197f(regime);
                    bencher.iter(|| native_bb9bc480ffdc197f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BB9BC480FFDC197F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bb9bc480ffdc197f(regime);
                    bencher.iter(|| rust_bb9bc480ffdc197f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BB9BC480FFDC197F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bb9bc480ffdc197f(regime);
                    bencher.iter(|| reference_bb9bc480ffdc197f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0056C63C4AFAAC7B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0056c63c4afaac7b(regime);
                    bencher.iter(|| rust_0056c63c4afaac7b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0056C63C4AFAAC7B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0056c63c4afaac7b(regime);
                    bencher.iter(|| reference_0056c63c4afaac7b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_04D69789B7330ABB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_04d69789b7330abb(regime);
                    bencher.iter(|| native_04d69789b7330abb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_04D69789B7330ABB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_04d69789b7330abb(regime);
                    bencher.iter(|| rust_04d69789b7330abb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_04D69789B7330ABB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_04d69789b7330abb(regime);
                    bencher.iter(|| reference_04d69789b7330abb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0D0C9CE02C339DBC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0d0c9ce02c339dbc(regime);
                    bencher.iter(|| native_0d0c9ce02c339dbc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0D0C9CE02C339DBC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0d0c9ce02c339dbc(regime);
                    bencher.iter(|| rust_0d0c9ce02c339dbc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0D0C9CE02C339DBC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0d0c9ce02c339dbc(regime);
                    bencher.iter(|| reference_0d0c9ce02c339dbc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1D3B0F1AEACFAF3E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1d3b0f1aeacfaf3e(regime);
                    bencher.iter(|| native_1d3b0f1aeacfaf3e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1D3B0F1AEACFAF3E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1d3b0f1aeacfaf3e(regime);
                    bencher.iter(|| rust_1d3b0f1aeacfaf3e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1D3B0F1AEACFAF3E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1d3b0f1aeacfaf3e(regime);
                    bencher.iter(|| reference_1d3b0f1aeacfaf3e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AD0AB3EBECEFDED1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ad0ab3ebecefded1(regime);
                    bencher.iter(|| native_ad0ab3ebecefded1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AD0AB3EBECEFDED1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ad0ab3ebecefded1(regime);
                    bencher.iter(|| rust_ad0ab3ebecefded1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AD0AB3EBECEFDED1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ad0ab3ebecefded1(regime);
                    bencher.iter(|| reference_ad0ab3ebecefded1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4E64E569DF230A20.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4e64e569df230a20(regime);
                    bencher.iter(|| native_4e64e569df230a20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4E64E569DF230A20.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4e64e569df230a20(regime);
                    bencher.iter(|| rust_4e64e569df230a20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4E64E569DF230A20.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4e64e569df230a20(regime);
                    bencher.iter(|| reference_4e64e569df230a20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E501F267530451C3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e501f267530451c3(regime);
                    bencher.iter(|| native_e501f267530451c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E501F267530451C3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e501f267530451c3(regime);
                    bencher.iter(|| rust_e501f267530451c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E501F267530451C3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e501f267530451c3(regime);
                    bencher.iter(|| reference_e501f267530451c3(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_EB1618DBBEC738A2 , REFERENCE_EB1618DBBEC738A2 , NATIVE_EE546FE82CB34FF8 , RUST_EE546FE82CB34FF8 , REFERENCE_EE546FE82CB34FF8 , NATIVE_F8B11617CBC13436 , RUST_F8B11617CBC13436 , REFERENCE_F8B11617CBC13436 , NATIVE_975CCD9323AAB95F , RUST_975CCD9323AAB95F , REFERENCE_975CCD9323AAB95F , NATIVE_C5F631D55600AB5C , RUST_C5F631D55600AB5C , REFERENCE_C5F631D55600AB5C , NATIVE_ADD1E360498E7236 , RUST_ADD1E360498E7236 , REFERENCE_ADD1E360498E7236 , NATIVE_331F3CB954722610 , RUST_331F3CB954722610 , REFERENCE_331F3CB954722610 , NATIVE_A86A4CB4CEFBB41B , RUST_A86A4CB4CEFBB41B , REFERENCE_A86A4CB4CEFBB41B , NATIVE_D86412CADFF67592 , RUST_D86412CADFF67592 , REFERENCE_D86412CADFF67592 , NATIVE_8DFDB04851CBC175 , RUST_8DFDB04851CBC175 , REFERENCE_8DFDB04851CBC175 , NATIVE_D646C7ADDF462507 , RUST_D646C7ADDF462507 , REFERENCE_D646C7ADDF462507 , RUST_D20AE6F4763D4797 , REFERENCE_D20AE6F4763D4797 , NATIVE_7332C353F861F7F1 , RUST_7332C353F861F7F1 , REFERENCE_7332C353F861F7F1 , NATIVE_840EA07248116C2F , RUST_840EA07248116C2F , REFERENCE_840EA07248116C2F , NATIVE_9C9F4A29262D706E , RUST_9C9F4A29262D706E , REFERENCE_9C9F4A29262D706E , NATIVE_AD5B098D299F6CE3 , RUST_AD5B098D299F6CE3 , REFERENCE_AD5B098D299F6CE3 , NATIVE_BB5A2EE9F5E91FEF , RUST_BB5A2EE9F5E91FEF , REFERENCE_BB5A2EE9F5E91FEF , NATIVE_8C61512B138FB3C5 , RUST_8C61512B138FB3C5 , REFERENCE_8C61512B138FB3C5 , NATIVE_E550EF55AA51EC4F , RUST_E550EF55AA51EC4F , REFERENCE_E550EF55AA51EC4F , NATIVE_1985620DF00E4A35 , RUST_1985620DF00E4A35 , REFERENCE_1985620DF00E4A35 , RUST_376C667C80418066 , REFERENCE_376C667C80418066 , NATIVE_E4AB619F4042DAAC , RUST_E4AB619F4042DAAC , REFERENCE_E4AB619F4042DAAC , NATIVE_459304A306EA1CEE , RUST_459304A306EA1CEE , REFERENCE_459304A306EA1CEE , NATIVE_5F801E48258F4A78 , RUST_5F801E48258F4A78 , REFERENCE_5F801E48258F4A78 , NATIVE_BB9BC480FFDC197F , RUST_BB9BC480FFDC197F , REFERENCE_BB9BC480FFDC197F , RUST_0056C63C4AFAAC7B , REFERENCE_0056C63C4AFAAC7B , NATIVE_04D69789B7330ABB , RUST_04D69789B7330ABB , REFERENCE_04D69789B7330ABB , NATIVE_0D0C9CE02C339DBC , RUST_0D0C9CE02C339DBC , REFERENCE_0D0C9CE02C339DBC , NATIVE_1D3B0F1AEACFAF3E , RUST_1D3B0F1AEACFAF3E , REFERENCE_1D3B0F1AEACFAF3E , NATIVE_AD0AB3EBECEFDED1 , RUST_AD0AB3EBECEFDED1 , REFERENCE_AD0AB3EBECEFDED1 , NATIVE_4E64E569DF230A20 , RUST_4E64E569DF230A20 , REFERENCE_4E64E569DF230A20 , NATIVE_E501F267530451C3 , RUST_E501F267530451C3 , REFERENCE_E501F267530451C3] , } , } ,);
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
