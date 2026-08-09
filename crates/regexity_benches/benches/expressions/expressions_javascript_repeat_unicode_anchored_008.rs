//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_repeat_unicode_anchored_008";
regexity::regex!(Native0, "^data:([^,]*),([\\s\\S]*)$", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^data:([^,]*),([\\s\\S]*)$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^Symbol\\((.*)\\)(.*)$", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^Symbol\\((.*)\\)(.*)$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^\\[(.*)\\]$", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^\\[(.*)\\]$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "^\\/\\*# sourceMappingURL=data:application\\/json;base64,(.*) \\*\\/$",
    dialect = JavaScript
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "^\\/\\*# sourceMappingURL=data:application\\/json;base64,(.*) \\*\\/$",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^\\^\\(\\?:(.*)\\)\\$$", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^\\^\\(\\?:(.*)\\)\\$$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "^\\[if(?<condition>[^\\]]*)\\]><!$",
    dialect = JavaScript
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^\\[if(?<condition>[^\\]]*)\\]><!$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^bench-(.*)\\.json$", dialect = JavaScript);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^bench-(.*)\\.json$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^\\[([\\s\\S]*)\\][#?*+!]?$", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^\\[([\\s\\S]*)\\][#?*+!]?$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "^<xmp\\b[^>]*>([\\s\\S]+?)<\\/xmp\\b[^>]*>",
    dialect = JavaScript
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "^<xmp\\b[^>]*>([\\s\\S]+?)<\\/xmp\\b[^>]*>",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "^<script\\b[^>]*>([\\s\\S]*?)(<\\/script\\b[^>]*>)",
    dialect = JavaScript
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "^<script\\b[^>]*>([\\s\\S]*?)(<\\/script\\b[^>]*>)",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "^<style\\b[^>]*>([\\s\\S]*?)(<\\/style\\b[^>]*>)",
    dialect = JavaScript
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "^<style\\b[^>]*>([\\s\\S]*?)(<\\/style\\b[^>]*>)",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "^@[a-z0-9][\\w.-]*:registry$",
    dialect = JavaScript
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^@[a-z0-9][\\w.-]*:registry$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "^\\[object .+?Constructor\\]$",
    dialect = JavaScript
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^\\[object .+?Constructor\\]$", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "^<!doctype[\\t\\n\\f\\r ]+([^\\t\\n\\f\\r >]+)",
    dialect = JavaScript
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "^<!doctype[\\t\\n\\f\\r ]+([^\\t\\n\\f\\r >]+)",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "^<[a-z-]+>[#?*+]*\\s*,\\s*<([a-z-]+)>$",
    dialect = JavaScript
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "^<[a-z-]+>[#?*+]*\\s*,\\s*<([a-z-]+)>$",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "^deno\\s+(\\d+\\.\\d+\\.\\d\\S*)",
    dialect = JavaScript
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^deno\\s+(\\d+\\.\\d+\\.\\d\\S*)", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "^interface\\s+(\\w+)\\s*:\\s*(\\w+)",
    dialect = JavaScript
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "^interface\\s+(\\w+)\\s*:\\s*(\\w+)",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^--no-.+", dialect = JavaScript);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^--no-.+", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^Bearer\\s+", dialect = JavaScript);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^Bearer\\s+", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^url\\(\\s+", dialect = JavaScript);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^url\\(\\s+", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^--.+", dialect = JavaScript);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^--.+", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^typeof\\s+", dialect = JavaScript);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^typeof\\s+", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^404\\s+", dialect = JavaScript);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^404\\s+", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^\\.\\.\\.\\s+", dialect = JavaScript);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^\\.\\.\\.\\s+", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^goroutine \\d+", dialect = JavaScript);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^goroutine \\d+", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^data:[^,;]+", dialect = JavaScript);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^data:[^,;]+", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^Copyright\\s+", dialect = JavaScript);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^Copyright\\s+", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^_\\.\\w+$", dialect = JavaScript);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^_\\.\\w+$", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^v\\d+$", dialect = JavaScript);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^v\\d+$", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^@[^/]+$", dialect = JavaScript);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^@[^/]+$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^pnpm\\d+$", dialect = JavaScript);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^pnpm\\d+$", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^Profile \\d+$", dialect = JavaScript);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^Profile \\d+$", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 12445usize,
        id: "a25b7e7a3d4eb03f",
        pattern: "^data:([^,]*),([\\s\\S]*)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright-core/src/server/webkit/webview/wvPage.ts",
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
        index: 10857usize,
        id: "dcd873efb73195f2",
        pattern: "^Symbol\\((.*)\\)(.*)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/pretty-format/src/index.ts",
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
        index: 11876usize,
        id: "23e214e57173d938",
        pattern: "^\\[(.*)\\]$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/utils/validate_deps.js",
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
        index: 11826usize,
        id: "392e4b43971ff7c9",
        pattern: "^\\/\\*# sourceMappingURL=data:application\\/json;base64,(.*) \\*\\/$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/integrations/utils.ts",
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
        index: 11955usize,
        id: "b2908d559178fcd8",
        pattern: "^\\^\\(\\?:(.*)\\)\\$$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/javascript/syntax.js",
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
        index: 11927usize,
        id: "e46565e16e20b37d",
        pattern: "^\\[if(?<condition>[^\\]]*)\\]><!$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-html/parse/conditional-comment.js",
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
        index: 12397usize,
        id: "f67e04ff42c997f9",
        pattern: "^bench-(.*)\\.json$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/scripts/submit-bench-data.js",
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
        index: 11897usize,
        id: "60248cc0d7361d9f",
        pattern: "^\\[([\\s\\S]*)\\][#?*+!]?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/tooling/generate-css-data.js",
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
        index: 10606usize,
        id: "ef278ceff5f464eb",
        pattern: "^<xmp\\b[^>]*>([\\s\\S]+?)<\\/xmp\\b[^>]*>",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/manual/resources/prettify.js",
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
        index: 10600usize,
        id: "4298791f3090cecf",
        pattern: "^<script\\b[^>]*>([\\s\\S]*?)(<\\/script\\b[^>]*>)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/manual/resources/prettify.js",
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
        index: 10603usize,
        id: "56c56623ad25aee3",
        pattern: "^<style\\b[^>]*>([\\s\\S]*?)(<\\/style\\b[^>]*>)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/manual/resources/prettify.js",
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
        index: 10655usize,
        id: "7a991511a5a972e6",
        pattern: "^@[a-z0-9][\\w.-]*:registry$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/cli/parse-cli-args/src/index.ts",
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
        index: 11929usize,
        id: "2f3f9b960b9505a2",
        pattern: "^\\[object .+?Constructor\\]$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/lodash/lodash/blob/a666ba591064c8011988275790ad7d625279f09c/lodash.js",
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
        index: 10561usize,
        id: "751bb77ee0bbdbd5",
        pattern: "^<!doctype[\\t\\n\\f\\r ]+([^\\t\\n\\f\\r >]+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/html/syntax.js",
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
        index: 10579usize,
        id: "efb4a4ebe73cea5d",
        pattern: "^<[a-z-]+>[#?*+]*\\s*,\\s*<([a-z-]+)>$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/tooling/generate-css-data.js",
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
        index: 12469usize,
        id: "c83be2e11536d0b5",
        pattern: "^deno\\s+(\\d+\\.\\d+\\.\\d\\S*)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/engine/runtime/system-version/src/index.ts",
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
        index: 12682usize,
        id: "241ba5f28da33938",
        pattern: "^interface\\s+(\\w+)\\s*:\\s*(\\w+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/tooling/generate-html-data.js",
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
        index: 10330usize,
        id: "081e36484b3c0740",
        pattern: "^--no-.+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright-core/src/tools/cli-client/minimist.ts",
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
        index: 10679usize,
        id: "11416096fb5cba66",
        pattern: "^Bearer\\s+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/releasing/commands/src/publish/executeTokenHelper.ts",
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
        index: 12894usize,
        id: "3145deccbfab01e4",
        pattern: "^url\\(\\s+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-css/printer-postcss.js",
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
        index: 10323usize,
        id: "4694fd866dfa207c",
        pattern: "^--.+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright-core/src/tools/cli-client/minimist.ts",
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
        index: 12885usize,
        id: "8d62a88af02f8a66",
        pattern: "^typeof\\s+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/DefinePlugin.js",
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
        index: 10524usize,
        id: "97042f493be90b0b",
        pattern: "^404\\s+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/lib/utils/error-message.js",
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
        index: 11790usize,
        id: "acb611be82028b1b",
        pattern: "^\\.\\.\\.\\s+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/scripts/gen-plugin-commands.js",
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
        index: 12553usize,
        id: "bbaa5bbad84b4dc4",
        pattern: "^goroutine \\d+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/TypeScript/blob/5739027c9a7df24e27123f453a50c011b37717b6/packages/vscode-typescript/src/client.ts",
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
        index: 12452usize,
        id: "c81c40306f079321",
        pattern: "^data:[^,;]+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/stats/DefaultStatsFactoryPlugin.js",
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
        index: 10696usize,
        id: "dc0ca85345540b48",
        pattern: "^Copyright\\s+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/d3/d3/blob/ca958d45217b4c15332d971b935451a6d4c978f4/rollup.config.js",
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
        index: 12345usize,
        id: "04288ce6f657a472",
        pattern: "^_\\.\\w+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/lodash/lodash/blob/a666ba591064c8011988275790ad7d625279f09c/lib/main/build-site.js",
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
        index: 12925usize,
        id: "2c85735b9a8b0f32",
        pattern: "^v\\d+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/store/controller/src/storeController/prune.ts",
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
        index: 10652usize,
        id: "63eda5b082ad8741",
        pattern: "^@[^/]+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/lib/commands/init.js",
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
        index: 12792usize,
        id: "7c576425c15038f7",
        pattern: "^pnpm\\d+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/.meta-updater/src/index.ts",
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
        index: 10830usize,
        id: "891fc05b56915d21",
        pattern: "^Profile \\d+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright-core/src/tools/utils/extension.ts",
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
    fn setup_rust_a25b7e7a3d4eb03f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A25B7E7A3D4EB03F,
        GROUP_NAME,
        "count_rust_data_s_s_a25b7e7a3d4eb03f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a25b7e7a3d4eb03f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a25b7e7a3d4eb03f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a25b7e7a3d4eb03f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a25b7e7a3d4eb03f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a25b7e7a3d4eb03f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a25b7e7a3d4eb03f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a25b7e7a3d4eb03f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a25b7e7a3d4eb03f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a25b7e7a3d4eb03f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a25b7e7a3d4eb03f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a25b7e7a3d4eb03f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a25b7e7a3d4eb03f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a25b7e7a3d4eb03f)]
    fn rust_a25b7e7a3d4eb03f(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a25b7e7a3d4eb03f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a25b7e7a3d4eb03f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A25B7E7A3D4EB03F,
        GROUP_NAME,
        "count_rust_data_s_s_a25b7e7a3d4eb03f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a25b7e7a3d4eb03f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a25b7e7a3d4eb03f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a25b7e7a3d4eb03f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a25b7e7a3d4eb03f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a25b7e7a3d4eb03f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a25b7e7a3d4eb03f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a25b7e7a3d4eb03f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a25b7e7a3d4eb03f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a25b7e7a3d4eb03f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a25b7e7a3d4eb03f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a25b7e7a3d4eb03f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a25b7e7a3d4eb03f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a25b7e7a3d4eb03f)]
    fn reference_a25b7e7a3d4eb03f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a25b7e7a3d4eb03f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dcd873efb73195f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DCD873EFB73195F2,
        GROUP_NAME,
        "count_javascript_symbol_dcd873efb73195f2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dcd873efb73195f2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dcd873efb73195f2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dcd873efb73195f2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dcd873efb73195f2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dcd873efb73195f2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dcd873efb73195f2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dcd873efb73195f2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dcd873efb73195f2)]
    #[bench::space_run(args = (8usize), setup = setup_native_dcd873efb73195f2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dcd873efb73195f2)]
    #[bench::alternating(args = (10usize), setup = setup_native_dcd873efb73195f2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dcd873efb73195f2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dcd873efb73195f2)]
    fn native_dcd873efb73195f2(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dcd873efb73195f2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dcd873efb73195f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DCD873EFB73195F2,
        GROUP_NAME,
        "count_rust_symbol_dcd873efb73195f2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dcd873efb73195f2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dcd873efb73195f2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dcd873efb73195f2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dcd873efb73195f2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dcd873efb73195f2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dcd873efb73195f2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dcd873efb73195f2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dcd873efb73195f2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dcd873efb73195f2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dcd873efb73195f2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dcd873efb73195f2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dcd873efb73195f2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dcd873efb73195f2)]
    fn rust_dcd873efb73195f2(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dcd873efb73195f2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dcd873efb73195f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DCD873EFB73195F2,
        GROUP_NAME,
        "count_rust_symbol_dcd873efb73195f2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dcd873efb73195f2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dcd873efb73195f2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dcd873efb73195f2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dcd873efb73195f2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dcd873efb73195f2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dcd873efb73195f2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dcd873efb73195f2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dcd873efb73195f2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dcd873efb73195f2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dcd873efb73195f2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dcd873efb73195f2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dcd873efb73195f2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dcd873efb73195f2)]
    fn reference_dcd873efb73195f2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dcd873efb73195f2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_23e214e57173d938(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_23E214E57173D938,
        GROUP_NAME,
        "count_javascript_pattern_23e214e57173d938"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_23e214e57173d938)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_23e214e57173d938)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_23e214e57173d938)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_23e214e57173d938)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_23e214e57173d938)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_23e214e57173d938)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_23e214e57173d938)]
    #[bench::zero_run(args = (7usize), setup = setup_native_23e214e57173d938)]
    #[bench::space_run(args = (8usize), setup = setup_native_23e214e57173d938)]
    #[bench::newline_run(args = (9usize), setup = setup_native_23e214e57173d938)]
    #[bench::alternating(args = (10usize), setup = setup_native_23e214e57173d938)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_23e214e57173d938)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_23e214e57173d938)]
    fn native_23e214e57173d938(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_23e214e57173d938"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_23e214e57173d938(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_23E214E57173D938,
        GROUP_NAME,
        "count_rust_pattern_23e214e57173d938"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_23e214e57173d938)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_23e214e57173d938)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_23e214e57173d938)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_23e214e57173d938)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_23e214e57173d938)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_23e214e57173d938)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_23e214e57173d938)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_23e214e57173d938)]
    #[bench::space_run(args = (8usize), setup = setup_rust_23e214e57173d938)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_23e214e57173d938)]
    #[bench::alternating(args = (10usize), setup = setup_rust_23e214e57173d938)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_23e214e57173d938)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_23e214e57173d938)]
    fn rust_23e214e57173d938(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_23e214e57173d938"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_23e214e57173d938(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_23E214E57173D938,
        GROUP_NAME,
        "count_rust_pattern_23e214e57173d938"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_23e214e57173d938)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_23e214e57173d938)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_23e214e57173d938)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_23e214e57173d938)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_23e214e57173d938)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_23e214e57173d938)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_23e214e57173d938)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_23e214e57173d938)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_23e214e57173d938)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_23e214e57173d938)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_23e214e57173d938)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_23e214e57173d938)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_23e214e57173d938)]
    fn reference_23e214e57173d938(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_23e214e57173d938"
        );
        std::hint::black_box(result)
    }
    fn setup_native_392e4b43971ff7c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_392E4B43971FF7C9,
        GROUP_NAME,
        "count_javascript_sourcemappingurl_data_applic_392e4b43971ff7c9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_392e4b43971ff7c9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_392e4b43971ff7c9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_392e4b43971ff7c9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_392e4b43971ff7c9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_392e4b43971ff7c9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_392e4b43971ff7c9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_392e4b43971ff7c9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_392e4b43971ff7c9)]
    #[bench::space_run(args = (8usize), setup = setup_native_392e4b43971ff7c9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_392e4b43971ff7c9)]
    #[bench::alternating(args = (10usize), setup = setup_native_392e4b43971ff7c9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_392e4b43971ff7c9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_392e4b43971ff7c9)]
    fn native_392e4b43971ff7c9(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_392e4b43971ff7c9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_392e4b43971ff7c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_392E4B43971FF7C9,
        GROUP_NAME,
        "count_rust_sourcemappingurl_data_applic_392e4b43971ff7c9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_392e4b43971ff7c9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_392e4b43971ff7c9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_392e4b43971ff7c9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_392e4b43971ff7c9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_392e4b43971ff7c9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_392e4b43971ff7c9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_392e4b43971ff7c9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_392e4b43971ff7c9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_392e4b43971ff7c9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_392e4b43971ff7c9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_392e4b43971ff7c9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_392e4b43971ff7c9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_392e4b43971ff7c9)]
    fn rust_392e4b43971ff7c9(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_392e4b43971ff7c9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_392e4b43971ff7c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_392E4B43971FF7C9,
        GROUP_NAME,
        "count_rust_sourcemappingurl_data_applic_392e4b43971ff7c9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_392e4b43971ff7c9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_392e4b43971ff7c9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_392e4b43971ff7c9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_392e4b43971ff7c9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_392e4b43971ff7c9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_392e4b43971ff7c9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_392e4b43971ff7c9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_392e4b43971ff7c9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_392e4b43971ff7c9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_392e4b43971ff7c9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_392e4b43971ff7c9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_392e4b43971ff7c9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_392e4b43971ff7c9)]
    fn reference_392e4b43971ff7c9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_392e4b43971ff7c9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b2908d559178fcd8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B2908D559178FCD8,
        GROUP_NAME,
        "count_javascript_pattern_b2908d559178fcd8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b2908d559178fcd8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b2908d559178fcd8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b2908d559178fcd8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b2908d559178fcd8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b2908d559178fcd8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b2908d559178fcd8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b2908d559178fcd8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b2908d559178fcd8)]
    #[bench::space_run(args = (8usize), setup = setup_native_b2908d559178fcd8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b2908d559178fcd8)]
    #[bench::alternating(args = (10usize), setup = setup_native_b2908d559178fcd8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b2908d559178fcd8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b2908d559178fcd8)]
    fn native_b2908d559178fcd8(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b2908d559178fcd8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b2908d559178fcd8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B2908D559178FCD8,
        GROUP_NAME,
        "count_rust_pattern_b2908d559178fcd8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b2908d559178fcd8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b2908d559178fcd8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b2908d559178fcd8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b2908d559178fcd8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b2908d559178fcd8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b2908d559178fcd8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b2908d559178fcd8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b2908d559178fcd8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b2908d559178fcd8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b2908d559178fcd8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b2908d559178fcd8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b2908d559178fcd8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b2908d559178fcd8)]
    fn rust_b2908d559178fcd8(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b2908d559178fcd8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b2908d559178fcd8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B2908D559178FCD8,
        GROUP_NAME,
        "count_rust_pattern_b2908d559178fcd8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b2908d559178fcd8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b2908d559178fcd8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b2908d559178fcd8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b2908d559178fcd8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b2908d559178fcd8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b2908d559178fcd8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b2908d559178fcd8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b2908d559178fcd8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b2908d559178fcd8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b2908d559178fcd8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b2908d559178fcd8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b2908d559178fcd8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b2908d559178fcd8)]
    fn reference_b2908d559178fcd8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b2908d559178fcd8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e46565e16e20b37d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E46565E16E20B37D,
        GROUP_NAME,
        "count_rust_if_condition_e46565e16e20b37d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e46565e16e20b37d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e46565e16e20b37d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e46565e16e20b37d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e46565e16e20b37d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e46565e16e20b37d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e46565e16e20b37d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e46565e16e20b37d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e46565e16e20b37d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e46565e16e20b37d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e46565e16e20b37d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e46565e16e20b37d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e46565e16e20b37d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e46565e16e20b37d)]
    fn rust_e46565e16e20b37d(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e46565e16e20b37d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e46565e16e20b37d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E46565E16E20B37D,
        GROUP_NAME,
        "count_rust_if_condition_e46565e16e20b37d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e46565e16e20b37d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e46565e16e20b37d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e46565e16e20b37d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e46565e16e20b37d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e46565e16e20b37d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e46565e16e20b37d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e46565e16e20b37d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e46565e16e20b37d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e46565e16e20b37d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e46565e16e20b37d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e46565e16e20b37d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e46565e16e20b37d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e46565e16e20b37d)]
    fn reference_e46565e16e20b37d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e46565e16e20b37d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f67e04ff42c997f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F67E04FF42C997F9,
        GROUP_NAME,
        "count_javascript_bench_json_f67e04ff42c997f9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f67e04ff42c997f9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f67e04ff42c997f9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f67e04ff42c997f9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f67e04ff42c997f9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f67e04ff42c997f9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f67e04ff42c997f9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f67e04ff42c997f9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f67e04ff42c997f9)]
    #[bench::space_run(args = (8usize), setup = setup_native_f67e04ff42c997f9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f67e04ff42c997f9)]
    #[bench::alternating(args = (10usize), setup = setup_native_f67e04ff42c997f9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f67e04ff42c997f9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f67e04ff42c997f9)]
    fn native_f67e04ff42c997f9(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f67e04ff42c997f9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f67e04ff42c997f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F67E04FF42C997F9,
        GROUP_NAME,
        "count_rust_bench_json_f67e04ff42c997f9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f67e04ff42c997f9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f67e04ff42c997f9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f67e04ff42c997f9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f67e04ff42c997f9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f67e04ff42c997f9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f67e04ff42c997f9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f67e04ff42c997f9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f67e04ff42c997f9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f67e04ff42c997f9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f67e04ff42c997f9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f67e04ff42c997f9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f67e04ff42c997f9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f67e04ff42c997f9)]
    fn rust_f67e04ff42c997f9(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f67e04ff42c997f9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f67e04ff42c997f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F67E04FF42C997F9,
        GROUP_NAME,
        "count_rust_bench_json_f67e04ff42c997f9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f67e04ff42c997f9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f67e04ff42c997f9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f67e04ff42c997f9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f67e04ff42c997f9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f67e04ff42c997f9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f67e04ff42c997f9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f67e04ff42c997f9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f67e04ff42c997f9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f67e04ff42c997f9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f67e04ff42c997f9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f67e04ff42c997f9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f67e04ff42c997f9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f67e04ff42c997f9)]
    fn reference_f67e04ff42c997f9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f67e04ff42c997f9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_60248cc0d7361d9f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_60248CC0D7361D9F,
        GROUP_NAME,
        "count_javascript_s_s_60248cc0d7361d9f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_60248cc0d7361d9f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_60248cc0d7361d9f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_60248cc0d7361d9f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_60248cc0d7361d9f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_60248cc0d7361d9f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_60248cc0d7361d9f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_60248cc0d7361d9f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_60248cc0d7361d9f)]
    #[bench::space_run(args = (8usize), setup = setup_native_60248cc0d7361d9f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_60248cc0d7361d9f)]
    #[bench::alternating(args = (10usize), setup = setup_native_60248cc0d7361d9f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_60248cc0d7361d9f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_60248cc0d7361d9f)]
    fn native_60248cc0d7361d9f(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_60248cc0d7361d9f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_60248cc0d7361d9f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_60248CC0D7361D9F, GROUP_NAME, "count_rust_s_s_60248cc0d7361d9f")]
    #[bench::empty(args = (0usize), setup = setup_rust_60248cc0d7361d9f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_60248cc0d7361d9f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_60248cc0d7361d9f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_60248cc0d7361d9f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_60248cc0d7361d9f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_60248cc0d7361d9f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_60248cc0d7361d9f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_60248cc0d7361d9f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_60248cc0d7361d9f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_60248cc0d7361d9f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_60248cc0d7361d9f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_60248cc0d7361d9f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_60248cc0d7361d9f)]
    fn rust_60248cc0d7361d9f(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_60248cc0d7361d9f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_60248cc0d7361d9f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_60248CC0D7361D9F,
        GROUP_NAME,
        "count_rust_s_s_60248cc0d7361d9f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_60248cc0d7361d9f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_60248cc0d7361d9f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_60248cc0d7361d9f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_60248cc0d7361d9f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_60248cc0d7361d9f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_60248cc0d7361d9f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_60248cc0d7361d9f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_60248cc0d7361d9f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_60248cc0d7361d9f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_60248cc0d7361d9f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_60248cc0d7361d9f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_60248cc0d7361d9f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_60248cc0d7361d9f)]
    fn reference_60248cc0d7361d9f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_60248cc0d7361d9f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ef278ceff5f464eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EF278CEFF5F464EB,
        GROUP_NAME,
        "count_javascript_xmp_b_s_s_ef278ceff5f464eb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ef278ceff5f464eb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ef278ceff5f464eb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ef278ceff5f464eb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ef278ceff5f464eb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ef278ceff5f464eb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ef278ceff5f464eb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ef278ceff5f464eb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ef278ceff5f464eb)]
    #[bench::space_run(args = (8usize), setup = setup_native_ef278ceff5f464eb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ef278ceff5f464eb)]
    #[bench::alternating(args = (10usize), setup = setup_native_ef278ceff5f464eb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ef278ceff5f464eb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ef278ceff5f464eb)]
    fn native_ef278ceff5f464eb(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ef278ceff5f464eb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ef278ceff5f464eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EF278CEFF5F464EB,
        GROUP_NAME,
        "count_rust_xmp_b_s_s_ef278ceff5f464eb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ef278ceff5f464eb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ef278ceff5f464eb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ef278ceff5f464eb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ef278ceff5f464eb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ef278ceff5f464eb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ef278ceff5f464eb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ef278ceff5f464eb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ef278ceff5f464eb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ef278ceff5f464eb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ef278ceff5f464eb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ef278ceff5f464eb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ef278ceff5f464eb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ef278ceff5f464eb)]
    fn rust_ef278ceff5f464eb(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ef278ceff5f464eb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ef278ceff5f464eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EF278CEFF5F464EB,
        GROUP_NAME,
        "count_rust_xmp_b_s_s_ef278ceff5f464eb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ef278ceff5f464eb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ef278ceff5f464eb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ef278ceff5f464eb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ef278ceff5f464eb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ef278ceff5f464eb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ef278ceff5f464eb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ef278ceff5f464eb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ef278ceff5f464eb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ef278ceff5f464eb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ef278ceff5f464eb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ef278ceff5f464eb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ef278ceff5f464eb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ef278ceff5f464eb)]
    fn reference_ef278ceff5f464eb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ef278ceff5f464eb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4298791f3090cecf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4298791F3090CECF,
        GROUP_NAME,
        "count_javascript_script_b_s_s_4298791f3090cecf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4298791f3090cecf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4298791f3090cecf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4298791f3090cecf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4298791f3090cecf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4298791f3090cecf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4298791f3090cecf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4298791f3090cecf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4298791f3090cecf)]
    #[bench::space_run(args = (8usize), setup = setup_native_4298791f3090cecf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4298791f3090cecf)]
    #[bench::alternating(args = (10usize), setup = setup_native_4298791f3090cecf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4298791f3090cecf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4298791f3090cecf)]
    fn native_4298791f3090cecf(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4298791f3090cecf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4298791f3090cecf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4298791F3090CECF,
        GROUP_NAME,
        "count_rust_script_b_s_s_4298791f3090cecf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4298791f3090cecf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4298791f3090cecf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4298791f3090cecf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4298791f3090cecf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4298791f3090cecf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4298791f3090cecf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4298791f3090cecf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4298791f3090cecf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4298791f3090cecf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4298791f3090cecf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4298791f3090cecf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4298791f3090cecf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4298791f3090cecf)]
    fn rust_4298791f3090cecf(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4298791f3090cecf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4298791f3090cecf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4298791F3090CECF,
        GROUP_NAME,
        "count_rust_script_b_s_s_4298791f3090cecf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4298791f3090cecf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4298791f3090cecf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4298791f3090cecf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4298791f3090cecf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4298791f3090cecf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4298791f3090cecf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4298791f3090cecf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4298791f3090cecf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4298791f3090cecf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4298791f3090cecf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4298791f3090cecf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4298791f3090cecf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4298791f3090cecf)]
    fn reference_4298791f3090cecf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4298791f3090cecf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_56c56623ad25aee3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_56C56623AD25AEE3,
        GROUP_NAME,
        "count_javascript_style_b_s_s_56c56623ad25aee3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_56c56623ad25aee3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_56c56623ad25aee3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_56c56623ad25aee3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_56c56623ad25aee3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_56c56623ad25aee3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_56c56623ad25aee3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_56c56623ad25aee3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_56c56623ad25aee3)]
    #[bench::space_run(args = (8usize), setup = setup_native_56c56623ad25aee3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_56c56623ad25aee3)]
    #[bench::alternating(args = (10usize), setup = setup_native_56c56623ad25aee3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_56c56623ad25aee3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_56c56623ad25aee3)]
    fn native_56c56623ad25aee3(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_56c56623ad25aee3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_56c56623ad25aee3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_56C56623AD25AEE3,
        GROUP_NAME,
        "count_rust_style_b_s_s_56c56623ad25aee3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_56c56623ad25aee3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_56c56623ad25aee3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_56c56623ad25aee3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_56c56623ad25aee3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_56c56623ad25aee3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_56c56623ad25aee3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_56c56623ad25aee3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_56c56623ad25aee3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_56c56623ad25aee3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_56c56623ad25aee3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_56c56623ad25aee3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_56c56623ad25aee3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_56c56623ad25aee3)]
    fn rust_56c56623ad25aee3(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_56c56623ad25aee3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_56c56623ad25aee3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_56C56623AD25AEE3,
        GROUP_NAME,
        "count_rust_style_b_s_s_56c56623ad25aee3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_56c56623ad25aee3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_56c56623ad25aee3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_56c56623ad25aee3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_56c56623ad25aee3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_56c56623ad25aee3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_56c56623ad25aee3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_56c56623ad25aee3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_56c56623ad25aee3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_56c56623ad25aee3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_56c56623ad25aee3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_56c56623ad25aee3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_56c56623ad25aee3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_56c56623ad25aee3)]
    fn reference_56c56623ad25aee3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_56c56623ad25aee3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7a991511a5a972e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7A991511A5A972E6,
        GROUP_NAME,
        "count_javascript_a_z0_9_w_7a991511a5a972e6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7a991511a5a972e6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7a991511a5a972e6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7a991511a5a972e6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7a991511a5a972e6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7a991511a5a972e6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7a991511a5a972e6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7a991511a5a972e6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7a991511a5a972e6)]
    #[bench::space_run(args = (8usize), setup = setup_native_7a991511a5a972e6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7a991511a5a972e6)]
    #[bench::alternating(args = (10usize), setup = setup_native_7a991511a5a972e6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7a991511a5a972e6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7a991511a5a972e6)]
    fn native_7a991511a5a972e6(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7a991511a5a972e6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7a991511a5a972e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7A991511A5A972E6,
        GROUP_NAME,
        "count_rust_a_z0_9_w_7a991511a5a972e6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7a991511a5a972e6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7a991511a5a972e6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7a991511a5a972e6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7a991511a5a972e6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7a991511a5a972e6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7a991511a5a972e6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7a991511a5a972e6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7a991511a5a972e6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7a991511a5a972e6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7a991511a5a972e6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7a991511a5a972e6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7a991511a5a972e6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7a991511a5a972e6)]
    fn rust_7a991511a5a972e6(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7a991511a5a972e6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7a991511a5a972e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7A991511A5A972E6,
        GROUP_NAME,
        "count_rust_a_z0_9_w_7a991511a5a972e6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7a991511a5a972e6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7a991511a5a972e6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7a991511a5a972e6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7a991511a5a972e6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7a991511a5a972e6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7a991511a5a972e6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7a991511a5a972e6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7a991511a5a972e6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7a991511a5a972e6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7a991511a5a972e6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7a991511a5a972e6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7a991511a5a972e6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7a991511a5a972e6)]
    fn reference_7a991511a5a972e6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7a991511a5a972e6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2f3f9b960b9505a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2F3F9B960B9505A2,
        GROUP_NAME,
        "count_javascript_object_constructor_2f3f9b960b9505a2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2f3f9b960b9505a2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2f3f9b960b9505a2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2f3f9b960b9505a2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2f3f9b960b9505a2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2f3f9b960b9505a2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2f3f9b960b9505a2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2f3f9b960b9505a2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2f3f9b960b9505a2)]
    #[bench::space_run(args = (8usize), setup = setup_native_2f3f9b960b9505a2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2f3f9b960b9505a2)]
    #[bench::alternating(args = (10usize), setup = setup_native_2f3f9b960b9505a2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2f3f9b960b9505a2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2f3f9b960b9505a2)]
    fn native_2f3f9b960b9505a2(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2f3f9b960b9505a2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2f3f9b960b9505a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2F3F9B960B9505A2,
        GROUP_NAME,
        "count_rust_object_constructor_2f3f9b960b9505a2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2f3f9b960b9505a2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2f3f9b960b9505a2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2f3f9b960b9505a2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2f3f9b960b9505a2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2f3f9b960b9505a2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2f3f9b960b9505a2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2f3f9b960b9505a2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2f3f9b960b9505a2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2f3f9b960b9505a2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2f3f9b960b9505a2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2f3f9b960b9505a2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2f3f9b960b9505a2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2f3f9b960b9505a2)]
    fn rust_2f3f9b960b9505a2(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2f3f9b960b9505a2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2f3f9b960b9505a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2F3F9B960B9505A2,
        GROUP_NAME,
        "count_rust_object_constructor_2f3f9b960b9505a2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2f3f9b960b9505a2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2f3f9b960b9505a2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2f3f9b960b9505a2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2f3f9b960b9505a2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2f3f9b960b9505a2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2f3f9b960b9505a2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2f3f9b960b9505a2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2f3f9b960b9505a2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2f3f9b960b9505a2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2f3f9b960b9505a2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2f3f9b960b9505a2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2f3f9b960b9505a2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2f3f9b960b9505a2)]
    fn reference_2f3f9b960b9505a2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2f3f9b960b9505a2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_751bb77ee0bbdbd5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_751BB77EE0BBDBD5,
        GROUP_NAME,
        "count_rust_doctype_t_n_f_751bb77ee0bbdbd5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_751bb77ee0bbdbd5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_751bb77ee0bbdbd5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_751bb77ee0bbdbd5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_751bb77ee0bbdbd5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_751bb77ee0bbdbd5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_751bb77ee0bbdbd5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_751bb77ee0bbdbd5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_751bb77ee0bbdbd5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_751bb77ee0bbdbd5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_751bb77ee0bbdbd5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_751bb77ee0bbdbd5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_751bb77ee0bbdbd5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_751bb77ee0bbdbd5)]
    fn rust_751bb77ee0bbdbd5(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_751bb77ee0bbdbd5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_751bb77ee0bbdbd5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_751BB77EE0BBDBD5,
        GROUP_NAME,
        "count_rust_doctype_t_n_f_751bb77ee0bbdbd5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_751bb77ee0bbdbd5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_751bb77ee0bbdbd5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_751bb77ee0bbdbd5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_751bb77ee0bbdbd5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_751bb77ee0bbdbd5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_751bb77ee0bbdbd5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_751bb77ee0bbdbd5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_751bb77ee0bbdbd5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_751bb77ee0bbdbd5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_751bb77ee0bbdbd5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_751bb77ee0bbdbd5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_751bb77ee0bbdbd5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_751bb77ee0bbdbd5)]
    fn reference_751bb77ee0bbdbd5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_751bb77ee0bbdbd5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_efb4a4ebe73cea5d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EFB4A4EBE73CEA5D,
        GROUP_NAME,
        "count_javascript_a_z_s_s_efb4a4ebe73cea5d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_efb4a4ebe73cea5d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_efb4a4ebe73cea5d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_efb4a4ebe73cea5d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_efb4a4ebe73cea5d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_efb4a4ebe73cea5d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_efb4a4ebe73cea5d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_efb4a4ebe73cea5d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_efb4a4ebe73cea5d)]
    #[bench::space_run(args = (8usize), setup = setup_native_efb4a4ebe73cea5d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_efb4a4ebe73cea5d)]
    #[bench::alternating(args = (10usize), setup = setup_native_efb4a4ebe73cea5d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_efb4a4ebe73cea5d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_efb4a4ebe73cea5d)]
    fn native_efb4a4ebe73cea5d(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_efb4a4ebe73cea5d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_efb4a4ebe73cea5d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EFB4A4EBE73CEA5D,
        GROUP_NAME,
        "count_rust_a_z_s_s_efb4a4ebe73cea5d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_efb4a4ebe73cea5d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_efb4a4ebe73cea5d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_efb4a4ebe73cea5d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_efb4a4ebe73cea5d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_efb4a4ebe73cea5d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_efb4a4ebe73cea5d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_efb4a4ebe73cea5d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_efb4a4ebe73cea5d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_efb4a4ebe73cea5d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_efb4a4ebe73cea5d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_efb4a4ebe73cea5d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_efb4a4ebe73cea5d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_efb4a4ebe73cea5d)]
    fn rust_efb4a4ebe73cea5d(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_efb4a4ebe73cea5d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_efb4a4ebe73cea5d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EFB4A4EBE73CEA5D,
        GROUP_NAME,
        "count_rust_a_z_s_s_efb4a4ebe73cea5d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_efb4a4ebe73cea5d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_efb4a4ebe73cea5d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_efb4a4ebe73cea5d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_efb4a4ebe73cea5d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_efb4a4ebe73cea5d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_efb4a4ebe73cea5d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_efb4a4ebe73cea5d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_efb4a4ebe73cea5d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_efb4a4ebe73cea5d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_efb4a4ebe73cea5d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_efb4a4ebe73cea5d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_efb4a4ebe73cea5d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_efb4a4ebe73cea5d)]
    fn reference_efb4a4ebe73cea5d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_efb4a4ebe73cea5d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c83be2e11536d0b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C83BE2E11536D0B5,
        GROUP_NAME,
        "count_javascript_deno_s_d_d_c83be2e11536d0b5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c83be2e11536d0b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c83be2e11536d0b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c83be2e11536d0b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c83be2e11536d0b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c83be2e11536d0b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c83be2e11536d0b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c83be2e11536d0b5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c83be2e11536d0b5)]
    #[bench::space_run(args = (8usize), setup = setup_native_c83be2e11536d0b5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c83be2e11536d0b5)]
    #[bench::alternating(args = (10usize), setup = setup_native_c83be2e11536d0b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c83be2e11536d0b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c83be2e11536d0b5)]
    fn native_c83be2e11536d0b5(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c83be2e11536d0b5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c83be2e11536d0b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C83BE2E11536D0B5,
        GROUP_NAME,
        "count_rust_deno_s_d_d_c83be2e11536d0b5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c83be2e11536d0b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c83be2e11536d0b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c83be2e11536d0b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c83be2e11536d0b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c83be2e11536d0b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c83be2e11536d0b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c83be2e11536d0b5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c83be2e11536d0b5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c83be2e11536d0b5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c83be2e11536d0b5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c83be2e11536d0b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c83be2e11536d0b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c83be2e11536d0b5)]
    fn rust_c83be2e11536d0b5(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c83be2e11536d0b5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c83be2e11536d0b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C83BE2E11536D0B5,
        GROUP_NAME,
        "count_rust_deno_s_d_d_c83be2e11536d0b5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c83be2e11536d0b5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c83be2e11536d0b5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c83be2e11536d0b5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c83be2e11536d0b5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c83be2e11536d0b5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c83be2e11536d0b5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c83be2e11536d0b5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c83be2e11536d0b5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c83be2e11536d0b5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c83be2e11536d0b5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c83be2e11536d0b5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c83be2e11536d0b5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c83be2e11536d0b5)]
    fn reference_c83be2e11536d0b5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c83be2e11536d0b5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_241ba5f28da33938(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_241BA5F28DA33938,
        GROUP_NAME,
        "count_javascript_interface_s_w_s_241ba5f28da33938"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_241ba5f28da33938)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_241ba5f28da33938)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_241ba5f28da33938)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_241ba5f28da33938)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_241ba5f28da33938)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_241ba5f28da33938)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_241ba5f28da33938)]
    #[bench::zero_run(args = (7usize), setup = setup_native_241ba5f28da33938)]
    #[bench::space_run(args = (8usize), setup = setup_native_241ba5f28da33938)]
    #[bench::newline_run(args = (9usize), setup = setup_native_241ba5f28da33938)]
    #[bench::alternating(args = (10usize), setup = setup_native_241ba5f28da33938)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_241ba5f28da33938)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_241ba5f28da33938)]
    fn native_241ba5f28da33938(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_241ba5f28da33938"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_241ba5f28da33938(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_241BA5F28DA33938,
        GROUP_NAME,
        "count_rust_interface_s_w_s_241ba5f28da33938"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_241ba5f28da33938)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_241ba5f28da33938)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_241ba5f28da33938)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_241ba5f28da33938)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_241ba5f28da33938)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_241ba5f28da33938)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_241ba5f28da33938)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_241ba5f28da33938)]
    #[bench::space_run(args = (8usize), setup = setup_rust_241ba5f28da33938)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_241ba5f28da33938)]
    #[bench::alternating(args = (10usize), setup = setup_rust_241ba5f28da33938)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_241ba5f28da33938)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_241ba5f28da33938)]
    fn rust_241ba5f28da33938(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_241ba5f28da33938"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_241ba5f28da33938(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_241BA5F28DA33938,
        GROUP_NAME,
        "count_rust_interface_s_w_s_241ba5f28da33938"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_241ba5f28da33938)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_241ba5f28da33938)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_241ba5f28da33938)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_241ba5f28da33938)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_241ba5f28da33938)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_241ba5f28da33938)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_241ba5f28da33938)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_241ba5f28da33938)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_241ba5f28da33938)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_241ba5f28da33938)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_241ba5f28da33938)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_241ba5f28da33938)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_241ba5f28da33938)]
    fn reference_241ba5f28da33938(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_241ba5f28da33938"
        );
        std::hint::black_box(result)
    }
    fn setup_native_081e36484b3c0740(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_081E36484B3C0740,
        GROUP_NAME,
        "count_javascript_no_081e36484b3c0740"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_081e36484b3c0740)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_081e36484b3c0740)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_081e36484b3c0740)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_081e36484b3c0740)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_081e36484b3c0740)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_081e36484b3c0740)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_081e36484b3c0740)]
    #[bench::zero_run(args = (7usize), setup = setup_native_081e36484b3c0740)]
    #[bench::space_run(args = (8usize), setup = setup_native_081e36484b3c0740)]
    #[bench::newline_run(args = (9usize), setup = setup_native_081e36484b3c0740)]
    #[bench::alternating(args = (10usize), setup = setup_native_081e36484b3c0740)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_081e36484b3c0740)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_081e36484b3c0740)]
    fn native_081e36484b3c0740(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_081e36484b3c0740"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_081e36484b3c0740(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_081E36484B3C0740, GROUP_NAME, "count_rust_no_081e36484b3c0740")]
    #[bench::empty(args = (0usize), setup = setup_rust_081e36484b3c0740)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_081e36484b3c0740)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_081e36484b3c0740)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_081e36484b3c0740)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_081e36484b3c0740)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_081e36484b3c0740)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_081e36484b3c0740)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_081e36484b3c0740)]
    #[bench::space_run(args = (8usize), setup = setup_rust_081e36484b3c0740)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_081e36484b3c0740)]
    #[bench::alternating(args = (10usize), setup = setup_rust_081e36484b3c0740)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_081e36484b3c0740)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_081e36484b3c0740)]
    fn rust_081e36484b3c0740(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_081e36484b3c0740"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_081e36484b3c0740(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_081E36484B3C0740,
        GROUP_NAME,
        "count_rust_no_081e36484b3c0740"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_081e36484b3c0740)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_081e36484b3c0740)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_081e36484b3c0740)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_081e36484b3c0740)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_081e36484b3c0740)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_081e36484b3c0740)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_081e36484b3c0740)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_081e36484b3c0740)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_081e36484b3c0740)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_081e36484b3c0740)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_081e36484b3c0740)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_081e36484b3c0740)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_081e36484b3c0740)]
    fn reference_081e36484b3c0740(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_081e36484b3c0740"
        );
        std::hint::black_box(result)
    }
    fn setup_native_11416096fb5cba66(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_11416096FB5CBA66,
        GROUP_NAME,
        "count_javascript_bearer_s_11416096fb5cba66"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_11416096fb5cba66)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_11416096fb5cba66)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_11416096fb5cba66)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_11416096fb5cba66)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_11416096fb5cba66)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_11416096fb5cba66)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_11416096fb5cba66)]
    #[bench::zero_run(args = (7usize), setup = setup_native_11416096fb5cba66)]
    #[bench::space_run(args = (8usize), setup = setup_native_11416096fb5cba66)]
    #[bench::newline_run(args = (9usize), setup = setup_native_11416096fb5cba66)]
    #[bench::alternating(args = (10usize), setup = setup_native_11416096fb5cba66)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_11416096fb5cba66)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_11416096fb5cba66)]
    fn native_11416096fb5cba66(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_11416096fb5cba66"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_11416096fb5cba66(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_11416096FB5CBA66,
        GROUP_NAME,
        "count_rust_bearer_s_11416096fb5cba66"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_11416096fb5cba66)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_11416096fb5cba66)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_11416096fb5cba66)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_11416096fb5cba66)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_11416096fb5cba66)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_11416096fb5cba66)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_11416096fb5cba66)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_11416096fb5cba66)]
    #[bench::space_run(args = (8usize), setup = setup_rust_11416096fb5cba66)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_11416096fb5cba66)]
    #[bench::alternating(args = (10usize), setup = setup_rust_11416096fb5cba66)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_11416096fb5cba66)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_11416096fb5cba66)]
    fn rust_11416096fb5cba66(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_11416096fb5cba66"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_11416096fb5cba66(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_11416096FB5CBA66,
        GROUP_NAME,
        "count_rust_bearer_s_11416096fb5cba66"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_11416096fb5cba66)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_11416096fb5cba66)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_11416096fb5cba66)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_11416096fb5cba66)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_11416096fb5cba66)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_11416096fb5cba66)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_11416096fb5cba66)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_11416096fb5cba66)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_11416096fb5cba66)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_11416096fb5cba66)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_11416096fb5cba66)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_11416096fb5cba66)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_11416096fb5cba66)]
    fn reference_11416096fb5cba66(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_11416096fb5cba66"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3145deccbfab01e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3145DECCBFAB01E4,
        GROUP_NAME,
        "count_javascript_url_s_3145deccbfab01e4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3145deccbfab01e4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3145deccbfab01e4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3145deccbfab01e4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3145deccbfab01e4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3145deccbfab01e4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3145deccbfab01e4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3145deccbfab01e4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3145deccbfab01e4)]
    #[bench::space_run(args = (8usize), setup = setup_native_3145deccbfab01e4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3145deccbfab01e4)]
    #[bench::alternating(args = (10usize), setup = setup_native_3145deccbfab01e4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3145deccbfab01e4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3145deccbfab01e4)]
    fn native_3145deccbfab01e4(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3145deccbfab01e4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3145deccbfab01e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3145DECCBFAB01E4, GROUP_NAME, "count_rust_url_s_3145deccbfab01e4")]
    #[bench::empty(args = (0usize), setup = setup_rust_3145deccbfab01e4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3145deccbfab01e4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3145deccbfab01e4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3145deccbfab01e4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3145deccbfab01e4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3145deccbfab01e4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3145deccbfab01e4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3145deccbfab01e4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3145deccbfab01e4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3145deccbfab01e4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3145deccbfab01e4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3145deccbfab01e4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3145deccbfab01e4)]
    fn rust_3145deccbfab01e4(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3145deccbfab01e4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3145deccbfab01e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3145DECCBFAB01E4,
        GROUP_NAME,
        "count_rust_url_s_3145deccbfab01e4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3145deccbfab01e4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3145deccbfab01e4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3145deccbfab01e4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3145deccbfab01e4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3145deccbfab01e4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3145deccbfab01e4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3145deccbfab01e4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3145deccbfab01e4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3145deccbfab01e4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3145deccbfab01e4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3145deccbfab01e4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3145deccbfab01e4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3145deccbfab01e4)]
    fn reference_3145deccbfab01e4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3145deccbfab01e4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4694fd866dfa207c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4694FD866DFA207C,
        GROUP_NAME,
        "count_javascript_pattern_4694fd866dfa207c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4694fd866dfa207c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4694fd866dfa207c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4694fd866dfa207c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4694fd866dfa207c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4694fd866dfa207c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4694fd866dfa207c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4694fd866dfa207c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4694fd866dfa207c)]
    #[bench::space_run(args = (8usize), setup = setup_native_4694fd866dfa207c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4694fd866dfa207c)]
    #[bench::alternating(args = (10usize), setup = setup_native_4694fd866dfa207c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4694fd866dfa207c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4694fd866dfa207c)]
    fn native_4694fd866dfa207c(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4694fd866dfa207c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4694fd866dfa207c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4694FD866DFA207C,
        GROUP_NAME,
        "count_rust_pattern_4694fd866dfa207c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4694fd866dfa207c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4694fd866dfa207c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4694fd866dfa207c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4694fd866dfa207c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4694fd866dfa207c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4694fd866dfa207c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4694fd866dfa207c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4694fd866dfa207c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4694fd866dfa207c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4694fd866dfa207c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4694fd866dfa207c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4694fd866dfa207c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4694fd866dfa207c)]
    fn rust_4694fd866dfa207c(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4694fd866dfa207c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4694fd866dfa207c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4694FD866DFA207C,
        GROUP_NAME,
        "count_rust_pattern_4694fd866dfa207c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4694fd866dfa207c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4694fd866dfa207c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4694fd866dfa207c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4694fd866dfa207c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4694fd866dfa207c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4694fd866dfa207c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4694fd866dfa207c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4694fd866dfa207c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4694fd866dfa207c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4694fd866dfa207c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4694fd866dfa207c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4694fd866dfa207c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4694fd866dfa207c)]
    fn reference_4694fd866dfa207c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4694fd866dfa207c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8d62a88af02f8a66(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8D62A88AF02F8A66,
        GROUP_NAME,
        "count_javascript_typeof_s_8d62a88af02f8a66"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8d62a88af02f8a66)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8d62a88af02f8a66)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8d62a88af02f8a66)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8d62a88af02f8a66)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8d62a88af02f8a66)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8d62a88af02f8a66)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8d62a88af02f8a66)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8d62a88af02f8a66)]
    #[bench::space_run(args = (8usize), setup = setup_native_8d62a88af02f8a66)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8d62a88af02f8a66)]
    #[bench::alternating(args = (10usize), setup = setup_native_8d62a88af02f8a66)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8d62a88af02f8a66)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8d62a88af02f8a66)]
    fn native_8d62a88af02f8a66(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8d62a88af02f8a66"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8d62a88af02f8a66(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8D62A88AF02F8A66,
        GROUP_NAME,
        "count_rust_typeof_s_8d62a88af02f8a66"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8d62a88af02f8a66)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8d62a88af02f8a66)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8d62a88af02f8a66)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8d62a88af02f8a66)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8d62a88af02f8a66)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8d62a88af02f8a66)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8d62a88af02f8a66)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8d62a88af02f8a66)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8d62a88af02f8a66)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8d62a88af02f8a66)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8d62a88af02f8a66)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8d62a88af02f8a66)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8d62a88af02f8a66)]
    fn rust_8d62a88af02f8a66(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8d62a88af02f8a66"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8d62a88af02f8a66(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8D62A88AF02F8A66,
        GROUP_NAME,
        "count_rust_typeof_s_8d62a88af02f8a66"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8d62a88af02f8a66)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8d62a88af02f8a66)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8d62a88af02f8a66)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8d62a88af02f8a66)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8d62a88af02f8a66)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8d62a88af02f8a66)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8d62a88af02f8a66)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8d62a88af02f8a66)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8d62a88af02f8a66)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8d62a88af02f8a66)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8d62a88af02f8a66)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8d62a88af02f8a66)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8d62a88af02f8a66)]
    fn reference_8d62a88af02f8a66(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8d62a88af02f8a66"
        );
        std::hint::black_box(result)
    }
    fn setup_native_97042f493be90b0b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_97042F493BE90B0B,
        GROUP_NAME,
        "count_javascript_404_s_97042f493be90b0b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_97042f493be90b0b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_97042f493be90b0b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_97042f493be90b0b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_97042f493be90b0b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_97042f493be90b0b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_97042f493be90b0b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_97042f493be90b0b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_97042f493be90b0b)]
    #[bench::space_run(args = (8usize), setup = setup_native_97042f493be90b0b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_97042f493be90b0b)]
    #[bench::alternating(args = (10usize), setup = setup_native_97042f493be90b0b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_97042f493be90b0b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_97042f493be90b0b)]
    fn native_97042f493be90b0b(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_97042f493be90b0b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_97042f493be90b0b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_97042F493BE90B0B, GROUP_NAME, "count_rust_404_s_97042f493be90b0b")]
    #[bench::empty(args = (0usize), setup = setup_rust_97042f493be90b0b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_97042f493be90b0b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_97042f493be90b0b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_97042f493be90b0b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_97042f493be90b0b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_97042f493be90b0b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_97042f493be90b0b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_97042f493be90b0b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_97042f493be90b0b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_97042f493be90b0b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_97042f493be90b0b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_97042f493be90b0b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_97042f493be90b0b)]
    fn rust_97042f493be90b0b(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_97042f493be90b0b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_97042f493be90b0b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_97042F493BE90B0B,
        GROUP_NAME,
        "count_rust_404_s_97042f493be90b0b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_97042f493be90b0b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_97042f493be90b0b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_97042f493be90b0b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_97042f493be90b0b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_97042f493be90b0b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_97042f493be90b0b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_97042f493be90b0b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_97042f493be90b0b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_97042f493be90b0b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_97042f493be90b0b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_97042f493be90b0b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_97042f493be90b0b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_97042f493be90b0b)]
    fn reference_97042f493be90b0b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_97042f493be90b0b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_acb611be82028b1b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ACB611BE82028B1B,
        GROUP_NAME,
        "count_javascript_s_acb611be82028b1b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_acb611be82028b1b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_acb611be82028b1b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_acb611be82028b1b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_acb611be82028b1b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_acb611be82028b1b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_acb611be82028b1b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_acb611be82028b1b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_acb611be82028b1b)]
    #[bench::space_run(args = (8usize), setup = setup_native_acb611be82028b1b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_acb611be82028b1b)]
    #[bench::alternating(args = (10usize), setup = setup_native_acb611be82028b1b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_acb611be82028b1b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_acb611be82028b1b)]
    fn native_acb611be82028b1b(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_acb611be82028b1b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_acb611be82028b1b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_ACB611BE82028B1B, GROUP_NAME, "count_rust_s_acb611be82028b1b")]
    #[bench::empty(args = (0usize), setup = setup_rust_acb611be82028b1b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_acb611be82028b1b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_acb611be82028b1b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_acb611be82028b1b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_acb611be82028b1b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_acb611be82028b1b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_acb611be82028b1b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_acb611be82028b1b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_acb611be82028b1b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_acb611be82028b1b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_acb611be82028b1b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_acb611be82028b1b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_acb611be82028b1b)]
    fn rust_acb611be82028b1b(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_acb611be82028b1b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_acb611be82028b1b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ACB611BE82028B1B,
        GROUP_NAME,
        "count_rust_s_acb611be82028b1b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_acb611be82028b1b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_acb611be82028b1b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_acb611be82028b1b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_acb611be82028b1b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_acb611be82028b1b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_acb611be82028b1b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_acb611be82028b1b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_acb611be82028b1b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_acb611be82028b1b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_acb611be82028b1b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_acb611be82028b1b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_acb611be82028b1b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_acb611be82028b1b)]
    fn reference_acb611be82028b1b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_acb611be82028b1b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bbaa5bbad84b4dc4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BBAA5BBAD84B4DC4,
        GROUP_NAME,
        "count_javascript_goroutine_d_bbaa5bbad84b4dc4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bbaa5bbad84b4dc4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bbaa5bbad84b4dc4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bbaa5bbad84b4dc4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bbaa5bbad84b4dc4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bbaa5bbad84b4dc4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bbaa5bbad84b4dc4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bbaa5bbad84b4dc4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bbaa5bbad84b4dc4)]
    #[bench::space_run(args = (8usize), setup = setup_native_bbaa5bbad84b4dc4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bbaa5bbad84b4dc4)]
    #[bench::alternating(args = (10usize), setup = setup_native_bbaa5bbad84b4dc4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bbaa5bbad84b4dc4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bbaa5bbad84b4dc4)]
    fn native_bbaa5bbad84b4dc4(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bbaa5bbad84b4dc4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bbaa5bbad84b4dc4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BBAA5BBAD84B4DC4,
        GROUP_NAME,
        "count_rust_goroutine_d_bbaa5bbad84b4dc4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bbaa5bbad84b4dc4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bbaa5bbad84b4dc4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bbaa5bbad84b4dc4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bbaa5bbad84b4dc4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bbaa5bbad84b4dc4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bbaa5bbad84b4dc4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bbaa5bbad84b4dc4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bbaa5bbad84b4dc4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bbaa5bbad84b4dc4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bbaa5bbad84b4dc4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bbaa5bbad84b4dc4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bbaa5bbad84b4dc4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bbaa5bbad84b4dc4)]
    fn rust_bbaa5bbad84b4dc4(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bbaa5bbad84b4dc4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bbaa5bbad84b4dc4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BBAA5BBAD84B4DC4,
        GROUP_NAME,
        "count_rust_goroutine_d_bbaa5bbad84b4dc4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bbaa5bbad84b4dc4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bbaa5bbad84b4dc4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bbaa5bbad84b4dc4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bbaa5bbad84b4dc4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bbaa5bbad84b4dc4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bbaa5bbad84b4dc4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bbaa5bbad84b4dc4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bbaa5bbad84b4dc4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bbaa5bbad84b4dc4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bbaa5bbad84b4dc4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bbaa5bbad84b4dc4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bbaa5bbad84b4dc4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bbaa5bbad84b4dc4)]
    fn reference_bbaa5bbad84b4dc4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bbaa5bbad84b4dc4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c81c40306f079321(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C81C40306F079321, GROUP_NAME, "count_rust_data_c81c40306f079321")]
    #[bench::empty(args = (0usize), setup = setup_rust_c81c40306f079321)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c81c40306f079321)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c81c40306f079321)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c81c40306f079321)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c81c40306f079321)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c81c40306f079321)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c81c40306f079321)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c81c40306f079321)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c81c40306f079321)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c81c40306f079321)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c81c40306f079321)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c81c40306f079321)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c81c40306f079321)]
    fn rust_c81c40306f079321(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c81c40306f079321"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c81c40306f079321(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C81C40306F079321,
        GROUP_NAME,
        "count_rust_data_c81c40306f079321"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c81c40306f079321)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c81c40306f079321)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c81c40306f079321)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c81c40306f079321)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c81c40306f079321)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c81c40306f079321)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c81c40306f079321)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c81c40306f079321)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c81c40306f079321)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c81c40306f079321)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c81c40306f079321)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c81c40306f079321)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c81c40306f079321)]
    fn reference_c81c40306f079321(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c81c40306f079321"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dc0ca85345540b48(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DC0CA85345540B48,
        GROUP_NAME,
        "count_javascript_copyright_s_dc0ca85345540b48"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dc0ca85345540b48)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dc0ca85345540b48)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dc0ca85345540b48)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dc0ca85345540b48)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dc0ca85345540b48)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dc0ca85345540b48)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dc0ca85345540b48)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dc0ca85345540b48)]
    #[bench::space_run(args = (8usize), setup = setup_native_dc0ca85345540b48)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dc0ca85345540b48)]
    #[bench::alternating(args = (10usize), setup = setup_native_dc0ca85345540b48)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dc0ca85345540b48)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dc0ca85345540b48)]
    fn native_dc0ca85345540b48(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dc0ca85345540b48"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dc0ca85345540b48(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DC0CA85345540B48,
        GROUP_NAME,
        "count_rust_copyright_s_dc0ca85345540b48"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dc0ca85345540b48)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dc0ca85345540b48)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dc0ca85345540b48)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dc0ca85345540b48)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dc0ca85345540b48)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dc0ca85345540b48)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dc0ca85345540b48)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dc0ca85345540b48)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dc0ca85345540b48)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dc0ca85345540b48)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dc0ca85345540b48)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dc0ca85345540b48)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dc0ca85345540b48)]
    fn rust_dc0ca85345540b48(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dc0ca85345540b48"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dc0ca85345540b48(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DC0CA85345540B48,
        GROUP_NAME,
        "count_rust_copyright_s_dc0ca85345540b48"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dc0ca85345540b48)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dc0ca85345540b48)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dc0ca85345540b48)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dc0ca85345540b48)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dc0ca85345540b48)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dc0ca85345540b48)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dc0ca85345540b48)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dc0ca85345540b48)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dc0ca85345540b48)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dc0ca85345540b48)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dc0ca85345540b48)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dc0ca85345540b48)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dc0ca85345540b48)]
    fn reference_dc0ca85345540b48(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dc0ca85345540b48"
        );
        std::hint::black_box(result)
    }
    fn setup_native_04288ce6f657a472(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_04288CE6F657A472,
        GROUP_NAME,
        "count_javascript_w_04288ce6f657a472"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_04288ce6f657a472)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_04288ce6f657a472)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_04288ce6f657a472)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_04288ce6f657a472)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_04288ce6f657a472)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_04288ce6f657a472)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_04288ce6f657a472)]
    #[bench::zero_run(args = (7usize), setup = setup_native_04288ce6f657a472)]
    #[bench::space_run(args = (8usize), setup = setup_native_04288ce6f657a472)]
    #[bench::newline_run(args = (9usize), setup = setup_native_04288ce6f657a472)]
    #[bench::alternating(args = (10usize), setup = setup_native_04288ce6f657a472)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_04288ce6f657a472)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_04288ce6f657a472)]
    fn native_04288ce6f657a472(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_04288ce6f657a472"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_04288ce6f657a472(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_04288CE6F657A472, GROUP_NAME, "count_rust_w_04288ce6f657a472")]
    #[bench::empty(args = (0usize), setup = setup_rust_04288ce6f657a472)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_04288ce6f657a472)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_04288ce6f657a472)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_04288ce6f657a472)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_04288ce6f657a472)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_04288ce6f657a472)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_04288ce6f657a472)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_04288ce6f657a472)]
    #[bench::space_run(args = (8usize), setup = setup_rust_04288ce6f657a472)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_04288ce6f657a472)]
    #[bench::alternating(args = (10usize), setup = setup_rust_04288ce6f657a472)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_04288ce6f657a472)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_04288ce6f657a472)]
    fn rust_04288ce6f657a472(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_04288ce6f657a472"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_04288ce6f657a472(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_04288CE6F657A472,
        GROUP_NAME,
        "count_rust_w_04288ce6f657a472"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_04288ce6f657a472)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_04288ce6f657a472)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_04288ce6f657a472)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_04288ce6f657a472)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_04288ce6f657a472)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_04288ce6f657a472)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_04288ce6f657a472)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_04288ce6f657a472)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_04288ce6f657a472)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_04288ce6f657a472)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_04288ce6f657a472)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_04288ce6f657a472)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_04288ce6f657a472)]
    fn reference_04288ce6f657a472(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_04288ce6f657a472"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2c85735b9a8b0f32(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2C85735B9A8B0F32,
        GROUP_NAME,
        "count_javascript_v_d_2c85735b9a8b0f32"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2c85735b9a8b0f32)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2c85735b9a8b0f32)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2c85735b9a8b0f32)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2c85735b9a8b0f32)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2c85735b9a8b0f32)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2c85735b9a8b0f32)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2c85735b9a8b0f32)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2c85735b9a8b0f32)]
    #[bench::space_run(args = (8usize), setup = setup_native_2c85735b9a8b0f32)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2c85735b9a8b0f32)]
    #[bench::alternating(args = (10usize), setup = setup_native_2c85735b9a8b0f32)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2c85735b9a8b0f32)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2c85735b9a8b0f32)]
    fn native_2c85735b9a8b0f32(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2c85735b9a8b0f32"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2c85735b9a8b0f32(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2C85735B9A8B0F32, GROUP_NAME, "count_rust_v_d_2c85735b9a8b0f32")]
    #[bench::empty(args = (0usize), setup = setup_rust_2c85735b9a8b0f32)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2c85735b9a8b0f32)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2c85735b9a8b0f32)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2c85735b9a8b0f32)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2c85735b9a8b0f32)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2c85735b9a8b0f32)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2c85735b9a8b0f32)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2c85735b9a8b0f32)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2c85735b9a8b0f32)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2c85735b9a8b0f32)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2c85735b9a8b0f32)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2c85735b9a8b0f32)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2c85735b9a8b0f32)]
    fn rust_2c85735b9a8b0f32(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2c85735b9a8b0f32"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2c85735b9a8b0f32(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2C85735B9A8B0F32,
        GROUP_NAME,
        "count_rust_v_d_2c85735b9a8b0f32"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2c85735b9a8b0f32)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2c85735b9a8b0f32)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2c85735b9a8b0f32)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2c85735b9a8b0f32)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2c85735b9a8b0f32)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2c85735b9a8b0f32)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2c85735b9a8b0f32)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2c85735b9a8b0f32)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2c85735b9a8b0f32)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2c85735b9a8b0f32)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2c85735b9a8b0f32)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2c85735b9a8b0f32)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2c85735b9a8b0f32)]
    fn reference_2c85735b9a8b0f32(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2c85735b9a8b0f32"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_63eda5b082ad8741(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_63EDA5B082AD8741,
        GROUP_NAME,
        "count_rust_pattern_63eda5b082ad8741"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_63eda5b082ad8741)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_63eda5b082ad8741)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_63eda5b082ad8741)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_63eda5b082ad8741)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_63eda5b082ad8741)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_63eda5b082ad8741)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_63eda5b082ad8741)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_63eda5b082ad8741)]
    #[bench::space_run(args = (8usize), setup = setup_rust_63eda5b082ad8741)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_63eda5b082ad8741)]
    #[bench::alternating(args = (10usize), setup = setup_rust_63eda5b082ad8741)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_63eda5b082ad8741)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_63eda5b082ad8741)]
    fn rust_63eda5b082ad8741(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_63eda5b082ad8741"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_63eda5b082ad8741(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_63EDA5B082AD8741,
        GROUP_NAME,
        "count_rust_pattern_63eda5b082ad8741"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_63eda5b082ad8741)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_63eda5b082ad8741)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_63eda5b082ad8741)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_63eda5b082ad8741)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_63eda5b082ad8741)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_63eda5b082ad8741)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_63eda5b082ad8741)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_63eda5b082ad8741)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_63eda5b082ad8741)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_63eda5b082ad8741)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_63eda5b082ad8741)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_63eda5b082ad8741)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_63eda5b082ad8741)]
    fn reference_63eda5b082ad8741(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_63eda5b082ad8741"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7c576425c15038f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7C576425C15038F7,
        GROUP_NAME,
        "count_javascript_pnpm_d_7c576425c15038f7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7c576425c15038f7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7c576425c15038f7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7c576425c15038f7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7c576425c15038f7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7c576425c15038f7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7c576425c15038f7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7c576425c15038f7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7c576425c15038f7)]
    #[bench::space_run(args = (8usize), setup = setup_native_7c576425c15038f7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7c576425c15038f7)]
    #[bench::alternating(args = (10usize), setup = setup_native_7c576425c15038f7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7c576425c15038f7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7c576425c15038f7)]
    fn native_7c576425c15038f7(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7c576425c15038f7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7c576425c15038f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7C576425C15038F7,
        GROUP_NAME,
        "count_rust_pnpm_d_7c576425c15038f7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7c576425c15038f7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7c576425c15038f7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7c576425c15038f7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7c576425c15038f7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7c576425c15038f7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7c576425c15038f7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7c576425c15038f7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7c576425c15038f7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7c576425c15038f7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7c576425c15038f7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7c576425c15038f7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7c576425c15038f7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7c576425c15038f7)]
    fn rust_7c576425c15038f7(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7c576425c15038f7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7c576425c15038f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7C576425C15038F7,
        GROUP_NAME,
        "count_rust_pnpm_d_7c576425c15038f7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7c576425c15038f7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7c576425c15038f7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7c576425c15038f7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7c576425c15038f7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7c576425c15038f7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7c576425c15038f7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7c576425c15038f7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7c576425c15038f7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7c576425c15038f7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7c576425c15038f7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7c576425c15038f7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7c576425c15038f7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7c576425c15038f7)]
    fn reference_7c576425c15038f7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7c576425c15038f7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_891fc05b56915d21(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_891FC05B56915D21,
        GROUP_NAME,
        "count_javascript_profile_d_891fc05b56915d21"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_891fc05b56915d21)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_891fc05b56915d21)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_891fc05b56915d21)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_891fc05b56915d21)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_891fc05b56915d21)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_891fc05b56915d21)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_891fc05b56915d21)]
    #[bench::zero_run(args = (7usize), setup = setup_native_891fc05b56915d21)]
    #[bench::space_run(args = (8usize), setup = setup_native_891fc05b56915d21)]
    #[bench::newline_run(args = (9usize), setup = setup_native_891fc05b56915d21)]
    #[bench::alternating(args = (10usize), setup = setup_native_891fc05b56915d21)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_891fc05b56915d21)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_891fc05b56915d21)]
    fn native_891fc05b56915d21(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_891fc05b56915d21"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_891fc05b56915d21(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_891FC05B56915D21,
        GROUP_NAME,
        "count_rust_profile_d_891fc05b56915d21"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_891fc05b56915d21)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_891fc05b56915d21)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_891fc05b56915d21)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_891fc05b56915d21)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_891fc05b56915d21)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_891fc05b56915d21)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_891fc05b56915d21)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_891fc05b56915d21)]
    #[bench::space_run(args = (8usize), setup = setup_rust_891fc05b56915d21)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_891fc05b56915d21)]
    #[bench::alternating(args = (10usize), setup = setup_rust_891fc05b56915d21)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_891fc05b56915d21)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_891fc05b56915d21)]
    fn rust_891fc05b56915d21(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_891fc05b56915d21"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_891fc05b56915d21(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_891FC05B56915D21,
        GROUP_NAME,
        "count_rust_profile_d_891fc05b56915d21"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_891fc05b56915d21)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_891fc05b56915d21)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_891fc05b56915d21)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_891fc05b56915d21)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_891fc05b56915d21)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_891fc05b56915d21)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_891fc05b56915d21)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_891fc05b56915d21)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_891fc05b56915d21)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_891fc05b56915d21)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_891fc05b56915d21)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_891fc05b56915d21)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_891fc05b56915d21)]
    fn reference_891fc05b56915d21(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_891fc05b56915d21"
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
                criterion::BenchmarkId::new(RUST_A25B7E7A3D4EB03F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a25b7e7a3d4eb03f(regime);
                    bencher.iter(|| rust_a25b7e7a3d4eb03f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A25B7E7A3D4EB03F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a25b7e7a3d4eb03f(regime);
                    bencher.iter(|| reference_a25b7e7a3d4eb03f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DCD873EFB73195F2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dcd873efb73195f2(regime);
                    bencher.iter(|| native_dcd873efb73195f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DCD873EFB73195F2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dcd873efb73195f2(regime);
                    bencher.iter(|| rust_dcd873efb73195f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DCD873EFB73195F2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dcd873efb73195f2(regime);
                    bencher.iter(|| reference_dcd873efb73195f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_23E214E57173D938.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_23e214e57173d938(regime);
                    bencher.iter(|| native_23e214e57173d938(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_23E214E57173D938.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_23e214e57173d938(regime);
                    bencher.iter(|| rust_23e214e57173d938(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_23E214E57173D938.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_23e214e57173d938(regime);
                    bencher.iter(|| reference_23e214e57173d938(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_392E4B43971FF7C9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_392e4b43971ff7c9(regime);
                    bencher.iter(|| native_392e4b43971ff7c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_392E4B43971FF7C9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_392e4b43971ff7c9(regime);
                    bencher.iter(|| rust_392e4b43971ff7c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_392E4B43971FF7C9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_392e4b43971ff7c9(regime);
                    bencher.iter(|| reference_392e4b43971ff7c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B2908D559178FCD8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b2908d559178fcd8(regime);
                    bencher.iter(|| native_b2908d559178fcd8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B2908D559178FCD8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b2908d559178fcd8(regime);
                    bencher.iter(|| rust_b2908d559178fcd8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B2908D559178FCD8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b2908d559178fcd8(regime);
                    bencher.iter(|| reference_b2908d559178fcd8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E46565E16E20B37D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e46565e16e20b37d(regime);
                    bencher.iter(|| rust_e46565e16e20b37d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E46565E16E20B37D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e46565e16e20b37d(regime);
                    bencher.iter(|| reference_e46565e16e20b37d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F67E04FF42C997F9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f67e04ff42c997f9(regime);
                    bencher.iter(|| native_f67e04ff42c997f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F67E04FF42C997F9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f67e04ff42c997f9(regime);
                    bencher.iter(|| rust_f67e04ff42c997f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F67E04FF42C997F9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f67e04ff42c997f9(regime);
                    bencher.iter(|| reference_f67e04ff42c997f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_60248CC0D7361D9F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_60248cc0d7361d9f(regime);
                    bencher.iter(|| native_60248cc0d7361d9f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_60248CC0D7361D9F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_60248cc0d7361d9f(regime);
                    bencher.iter(|| rust_60248cc0d7361d9f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_60248CC0D7361D9F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_60248cc0d7361d9f(regime);
                    bencher.iter(|| reference_60248cc0d7361d9f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EF278CEFF5F464EB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ef278ceff5f464eb(regime);
                    bencher.iter(|| native_ef278ceff5f464eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EF278CEFF5F464EB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ef278ceff5f464eb(regime);
                    bencher.iter(|| rust_ef278ceff5f464eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EF278CEFF5F464EB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ef278ceff5f464eb(regime);
                    bencher.iter(|| reference_ef278ceff5f464eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4298791F3090CECF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4298791f3090cecf(regime);
                    bencher.iter(|| native_4298791f3090cecf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4298791F3090CECF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4298791f3090cecf(regime);
                    bencher.iter(|| rust_4298791f3090cecf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4298791F3090CECF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4298791f3090cecf(regime);
                    bencher.iter(|| reference_4298791f3090cecf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_56C56623AD25AEE3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_56c56623ad25aee3(regime);
                    bencher.iter(|| native_56c56623ad25aee3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_56C56623AD25AEE3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_56c56623ad25aee3(regime);
                    bencher.iter(|| rust_56c56623ad25aee3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_56C56623AD25AEE3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_56c56623ad25aee3(regime);
                    bencher.iter(|| reference_56c56623ad25aee3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7A991511A5A972E6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7a991511a5a972e6(regime);
                    bencher.iter(|| native_7a991511a5a972e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7A991511A5A972E6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7a991511a5a972e6(regime);
                    bencher.iter(|| rust_7a991511a5a972e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7A991511A5A972E6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7a991511a5a972e6(regime);
                    bencher.iter(|| reference_7a991511a5a972e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2F3F9B960B9505A2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2f3f9b960b9505a2(regime);
                    bencher.iter(|| native_2f3f9b960b9505a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2F3F9B960B9505A2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2f3f9b960b9505a2(regime);
                    bencher.iter(|| rust_2f3f9b960b9505a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2F3F9B960B9505A2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2f3f9b960b9505a2(regime);
                    bencher.iter(|| reference_2f3f9b960b9505a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_751BB77EE0BBDBD5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_751bb77ee0bbdbd5(regime);
                    bencher.iter(|| rust_751bb77ee0bbdbd5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_751BB77EE0BBDBD5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_751bb77ee0bbdbd5(regime);
                    bencher.iter(|| reference_751bb77ee0bbdbd5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EFB4A4EBE73CEA5D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_efb4a4ebe73cea5d(regime);
                    bencher.iter(|| native_efb4a4ebe73cea5d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EFB4A4EBE73CEA5D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_efb4a4ebe73cea5d(regime);
                    bencher.iter(|| rust_efb4a4ebe73cea5d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EFB4A4EBE73CEA5D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_efb4a4ebe73cea5d(regime);
                    bencher.iter(|| reference_efb4a4ebe73cea5d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C83BE2E11536D0B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c83be2e11536d0b5(regime);
                    bencher.iter(|| native_c83be2e11536d0b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C83BE2E11536D0B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c83be2e11536d0b5(regime);
                    bencher.iter(|| rust_c83be2e11536d0b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C83BE2E11536D0B5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c83be2e11536d0b5(regime);
                    bencher.iter(|| reference_c83be2e11536d0b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_241BA5F28DA33938.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_241ba5f28da33938(regime);
                    bencher.iter(|| native_241ba5f28da33938(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_241BA5F28DA33938.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_241ba5f28da33938(regime);
                    bencher.iter(|| rust_241ba5f28da33938(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_241BA5F28DA33938.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_241ba5f28da33938(regime);
                    bencher.iter(|| reference_241ba5f28da33938(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_081E36484B3C0740.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_081e36484b3c0740(regime);
                    bencher.iter(|| native_081e36484b3c0740(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_081E36484B3C0740.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_081e36484b3c0740(regime);
                    bencher.iter(|| rust_081e36484b3c0740(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_081E36484B3C0740.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_081e36484b3c0740(regime);
                    bencher.iter(|| reference_081e36484b3c0740(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_11416096FB5CBA66.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_11416096fb5cba66(regime);
                    bencher.iter(|| native_11416096fb5cba66(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_11416096FB5CBA66.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_11416096fb5cba66(regime);
                    bencher.iter(|| rust_11416096fb5cba66(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_11416096FB5CBA66.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_11416096fb5cba66(regime);
                    bencher.iter(|| reference_11416096fb5cba66(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3145DECCBFAB01E4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3145deccbfab01e4(regime);
                    bencher.iter(|| native_3145deccbfab01e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3145DECCBFAB01E4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3145deccbfab01e4(regime);
                    bencher.iter(|| rust_3145deccbfab01e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3145DECCBFAB01E4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3145deccbfab01e4(regime);
                    bencher.iter(|| reference_3145deccbfab01e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4694FD866DFA207C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4694fd866dfa207c(regime);
                    bencher.iter(|| native_4694fd866dfa207c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4694FD866DFA207C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4694fd866dfa207c(regime);
                    bencher.iter(|| rust_4694fd866dfa207c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4694FD866DFA207C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4694fd866dfa207c(regime);
                    bencher.iter(|| reference_4694fd866dfa207c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8D62A88AF02F8A66.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8d62a88af02f8a66(regime);
                    bencher.iter(|| native_8d62a88af02f8a66(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8D62A88AF02F8A66.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8d62a88af02f8a66(regime);
                    bencher.iter(|| rust_8d62a88af02f8a66(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8D62A88AF02F8A66.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8d62a88af02f8a66(regime);
                    bencher.iter(|| reference_8d62a88af02f8a66(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_97042F493BE90B0B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_97042f493be90b0b(regime);
                    bencher.iter(|| native_97042f493be90b0b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_97042F493BE90B0B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_97042f493be90b0b(regime);
                    bencher.iter(|| rust_97042f493be90b0b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_97042F493BE90B0B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_97042f493be90b0b(regime);
                    bencher.iter(|| reference_97042f493be90b0b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ACB611BE82028B1B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_acb611be82028b1b(regime);
                    bencher.iter(|| native_acb611be82028b1b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ACB611BE82028B1B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_acb611be82028b1b(regime);
                    bencher.iter(|| rust_acb611be82028b1b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ACB611BE82028B1B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_acb611be82028b1b(regime);
                    bencher.iter(|| reference_acb611be82028b1b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BBAA5BBAD84B4DC4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bbaa5bbad84b4dc4(regime);
                    bencher.iter(|| native_bbaa5bbad84b4dc4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BBAA5BBAD84B4DC4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bbaa5bbad84b4dc4(regime);
                    bencher.iter(|| rust_bbaa5bbad84b4dc4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BBAA5BBAD84B4DC4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bbaa5bbad84b4dc4(regime);
                    bencher.iter(|| reference_bbaa5bbad84b4dc4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C81C40306F079321.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c81c40306f079321(regime);
                    bencher.iter(|| rust_c81c40306f079321(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C81C40306F079321.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c81c40306f079321(regime);
                    bencher.iter(|| reference_c81c40306f079321(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DC0CA85345540B48.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dc0ca85345540b48(regime);
                    bencher.iter(|| native_dc0ca85345540b48(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DC0CA85345540B48.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dc0ca85345540b48(regime);
                    bencher.iter(|| rust_dc0ca85345540b48(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DC0CA85345540B48.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dc0ca85345540b48(regime);
                    bencher.iter(|| reference_dc0ca85345540b48(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_04288CE6F657A472.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_04288ce6f657a472(regime);
                    bencher.iter(|| native_04288ce6f657a472(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_04288CE6F657A472.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_04288ce6f657a472(regime);
                    bencher.iter(|| rust_04288ce6f657a472(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_04288CE6F657A472.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_04288ce6f657a472(regime);
                    bencher.iter(|| reference_04288ce6f657a472(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2C85735B9A8B0F32.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2c85735b9a8b0f32(regime);
                    bencher.iter(|| native_2c85735b9a8b0f32(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2C85735B9A8B0F32.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2c85735b9a8b0f32(regime);
                    bencher.iter(|| rust_2c85735b9a8b0f32(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2C85735B9A8B0F32.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2c85735b9a8b0f32(regime);
                    bencher.iter(|| reference_2c85735b9a8b0f32(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_63EDA5B082AD8741.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_63eda5b082ad8741(regime);
                    bencher.iter(|| rust_63eda5b082ad8741(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_63EDA5B082AD8741.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_63eda5b082ad8741(regime);
                    bencher.iter(|| reference_63eda5b082ad8741(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7C576425C15038F7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7c576425c15038f7(regime);
                    bencher.iter(|| native_7c576425c15038f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7C576425C15038F7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7c576425c15038f7(regime);
                    bencher.iter(|| rust_7c576425c15038f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7C576425C15038F7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7c576425c15038f7(regime);
                    bencher.iter(|| reference_7c576425c15038f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_891FC05B56915D21.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_891fc05b56915d21(regime);
                    bencher.iter(|| native_891fc05b56915d21(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_891FC05B56915D21.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_891fc05b56915d21(regime);
                    bencher.iter(|| rust_891fc05b56915d21(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_891FC05B56915D21.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_891fc05b56915d21(regime);
                    bencher.iter(|| reference_891fc05b56915d21(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_A25B7E7A3D4EB03F , REFERENCE_A25B7E7A3D4EB03F , NATIVE_DCD873EFB73195F2 , RUST_DCD873EFB73195F2 , REFERENCE_DCD873EFB73195F2 , NATIVE_23E214E57173D938 , RUST_23E214E57173D938 , REFERENCE_23E214E57173D938 , NATIVE_392E4B43971FF7C9 , RUST_392E4B43971FF7C9 , REFERENCE_392E4B43971FF7C9 , NATIVE_B2908D559178FCD8 , RUST_B2908D559178FCD8 , REFERENCE_B2908D559178FCD8 , RUST_E46565E16E20B37D , REFERENCE_E46565E16E20B37D , NATIVE_F67E04FF42C997F9 , RUST_F67E04FF42C997F9 , REFERENCE_F67E04FF42C997F9 , NATIVE_60248CC0D7361D9F , RUST_60248CC0D7361D9F , REFERENCE_60248CC0D7361D9F , NATIVE_EF278CEFF5F464EB , RUST_EF278CEFF5F464EB , REFERENCE_EF278CEFF5F464EB , NATIVE_4298791F3090CECF , RUST_4298791F3090CECF , REFERENCE_4298791F3090CECF , NATIVE_56C56623AD25AEE3 , RUST_56C56623AD25AEE3 , REFERENCE_56C56623AD25AEE3 , NATIVE_7A991511A5A972E6 , RUST_7A991511A5A972E6 , REFERENCE_7A991511A5A972E6 , NATIVE_2F3F9B960B9505A2 , RUST_2F3F9B960B9505A2 , REFERENCE_2F3F9B960B9505A2 , RUST_751BB77EE0BBDBD5 , REFERENCE_751BB77EE0BBDBD5 , NATIVE_EFB4A4EBE73CEA5D , RUST_EFB4A4EBE73CEA5D , REFERENCE_EFB4A4EBE73CEA5D , NATIVE_C83BE2E11536D0B5 , RUST_C83BE2E11536D0B5 , REFERENCE_C83BE2E11536D0B5 , NATIVE_241BA5F28DA33938 , RUST_241BA5F28DA33938 , REFERENCE_241BA5F28DA33938 , NATIVE_081E36484B3C0740 , RUST_081E36484B3C0740 , REFERENCE_081E36484B3C0740 , NATIVE_11416096FB5CBA66 , RUST_11416096FB5CBA66 , REFERENCE_11416096FB5CBA66 , NATIVE_3145DECCBFAB01E4 , RUST_3145DECCBFAB01E4 , REFERENCE_3145DECCBFAB01E4 , NATIVE_4694FD866DFA207C , RUST_4694FD866DFA207C , REFERENCE_4694FD866DFA207C , NATIVE_8D62A88AF02F8A66 , RUST_8D62A88AF02F8A66 , REFERENCE_8D62A88AF02F8A66 , NATIVE_97042F493BE90B0B , RUST_97042F493BE90B0B , REFERENCE_97042F493BE90B0B , NATIVE_ACB611BE82028B1B , RUST_ACB611BE82028B1B , REFERENCE_ACB611BE82028B1B , NATIVE_BBAA5BBAD84B4DC4 , RUST_BBAA5BBAD84B4DC4 , REFERENCE_BBAA5BBAD84B4DC4 , RUST_C81C40306F079321 , REFERENCE_C81C40306F079321 , NATIVE_DC0CA85345540B48 , RUST_DC0CA85345540B48 , REFERENCE_DC0CA85345540B48 , NATIVE_04288CE6F657A472 , RUST_04288CE6F657A472 , REFERENCE_04288CE6F657A472 , NATIVE_2C85735B9A8B0F32 , RUST_2C85735B9A8B0F32 , REFERENCE_2C85735B9A8B0F32 , RUST_63EDA5B082AD8741 , REFERENCE_63EDA5B082AD8741 , NATIVE_7C576425C15038F7 , RUST_7C576425C15038F7 , REFERENCE_7C576425C15038F7 , NATIVE_891FC05B56915D21 , RUST_891FC05B56915D21 , REFERENCE_891FC05B56915D21] , } , } ,);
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
