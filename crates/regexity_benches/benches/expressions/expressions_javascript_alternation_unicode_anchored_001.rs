//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_alternation_unicode_anchored_001";
regexity::regex!(Native0, "^(for|while|if).*\\(.*\\)$", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^(for|while|if).*\\(.*\\)$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "^(DIR|FILE|vector|(de|priority_)?queue|list|stack|(const_)?iterator|(multi)?(set|map)|bitset|u?(int|float)\\d*)\\b",
    dialect = JavaScript
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "^(DIR|FILE|vector|(de|priority_)?queue|list|stack|(const_)?iterator|(multi)?(set|map)|bitset|u?(int|float)\\d*)\\b",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "^(for|while|if|try).*\\(.*\\)$",
    dialect = JavaScript
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^(for|while|if|try).*\\(.*\\)$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "^(Examples|Docs|Manual|Editor|Tests|Build|Global|TSL|WebGLRenderer|WebGPURenderer|Renderer|Scripts|Utils):\\s*",
    dialect = JavaScript
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "^(Examples|Docs|Manual|Editor|Tests|Build|Global|TSL|WebGLRenderer|WebGPURenderer|Renderer|Scripts|Utils):\\s*",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "^\\d+\\.\\d+\\.\\d+-(nightly|rc|test|v8-canary)",
    dialect = JavaScript
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "^\\d+\\.\\d+\\.\\d+-(nightly|rc|test|v8-canary)",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "^\\d+\\.\\d+\\.\\d+-(?:alpha|beta)-(.+)$",
    dialect = JavaScript
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "^\\d+\\.\\d+\\.\\d+-(?:alpha|beta)-(.+)$",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "^\\s+at(?:(?:.jasmine-)|\\s+jasmine\\.buildExpectationResult)",
    dialect = JavaScript
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "^\\s+at(?:(?:.jasmine-)|\\s+jasmine\\.buildExpectationResult)",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "^\\s+(?:!\\s+cache-control\\s*$|cache-control\\s*:)",
    dialect = JavaScript
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "^\\s+(?:!\\s+cache-control\\s*$|cache-control\\s*:)",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^(?:\\w| )+", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^(?:\\w| )+", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "^#{4} (.*?)\\((#\\d{4,}|\\[#\\d{4,}\\])",
    dialect = JavaScript
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "^#{4} (.*?)\\((#\\d{4,}|\\[#\\d{4,}\\])",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "^(async )*function(\\(|\\s)",
    dialect = JavaScript
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^(async )*function(\\(|\\s)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "^(?:\\/|\\*)*\\s*@(ts-expect-error|ts-ignore)",
    dialect = JavaScript
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "^(?:\\/|\\*)*\\s*@(ts-expect-error|ts-ignore)",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^\\s*(at|in)\\s.+(:\\d+)", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^\\s*(at|in)\\s.+(:\\d+)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "^\\s*import\\b[\\s\\S]*?(?:from\\s+['\"][^'\"]*['\"]|['\"][^'\"]*['\"]);?\\s*$",
    dialect = JavaScript
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "^\\s*import\\b[\\s\\S]*?(?:from\\s+['\"][^'\"]*['\"]|['\"][^'\"]*['\"]);?\\s*$",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "^\\s*export\\s+const\\s+prerender\\s*=\\s*(true|false);?",
    dialect = JavaScript
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "^\\s*export\\s+const\\s+prerender\\s*=\\s*(true|false);?",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "^\\s*\\[\\s*(-?(?:\\d*\\.?\\d+[a-z%]*|∞))\\s*,\\s*(-?(?:\\d*\\.?\\d+[a-z%]*|∞))\\s*\\]",
    dialect = JavaScript
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "^\\s*\\[\\s*(-?(?:\\d*\\.?\\d+[a-z%]*|∞))\\s*,\\s*(-?(?:\\d*\\.?\\d+[a-z%]*|∞))\\s*\\]",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "^\\s*cssmodules-pure-no-check(?:\\s|$)",
    dialect = JavaScript
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "^\\s*cssmodules-pure-no-check(?:\\s|$)",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "^\\s*cssmodules-pure-ignore(?:\\s|$)",
    dialect = JavaScript
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "^\\s*cssmodules-pure-ignore(?:\\s|$)",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "^\\s*(?:eslint|jshint\\s+|jslint\\s+|istanbul\\s+|globals?\\s+|exported\\s+|jscs)",
    dialect = JavaScript
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "^\\s*(?:eslint|jshint\\s+|jslint\\s+|istanbul\\s+|globals?\\s+|exported\\s+|jscs)",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "^\\s*(?:author|user):\\s*@?([^\\s]+)",
    dialect = JavaScript
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "^\\s*(?:author|user):\\s*@?([^\\s]+)",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "^\\s*(?:pr|pull|pull\\s+request):\\s*#?(\\d+)",
    dialect = JavaScript
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "^\\s*(?:pr|pull|pull\\s+request):\\s*#?(\\d+)",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "^(?:[^\\\\]|\\\\.)*\\\\(?:[1-9]|0\\d)",
    dialect = JavaScript
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "^(?:[^\\\\]|\\\\.)*\\\\(?:[1-9]|0\\d)",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "^(?:const |in |out )*(\\w+)",
    dialect = JavaScript
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^(?:const |in |out )*(\\w+)", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "^(async)?\\s*function(\\s|\\()",
    dialect = JavaScript
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^(async)?\\s*function(\\s|\\()", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "^[+-]?(?:\\d+\\.?\\d*|\\.\\d+)$",
    dialect = JavaScript
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^[+-]?(?:\\d+\\.?\\d*|\\.\\d+)$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "^[+-]?(?:\\d+\\.?\\d*|\\.\\d+)%?$",
    dialect = JavaScript
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^[+-]?(?:\\d+\\.?\\d*|\\.\\d+)%?$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "^[+-]?(?:\\d+\\.?\\d*|\\.\\d+)(?:s|ms)$",
    dialect = JavaScript
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "^[+-]?(?:\\d+\\.?\\d*|\\.\\d+)(?:s|ms)$",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^-?(\\d+|\\.\\d+)(.*?)$", dialect = JavaScript);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^-?(\\d+|\\.\\d+)(.*?)$", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "^(?:view-source:)?(?:chrome|edge):\\/*([^/?#]+)",
    dialect = JavaScript
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "^(?:view-source:)?(?:chrome|edge):\\/*([^/?#]+)",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^<%([\\s\\S]+?)(?:%>|$)", dialect = JavaScript);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^<%([\\s\\S]+?)(?:%>|$)", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "^<\\?([\\s\\S]+?)(?:\\?>|$)",
    dialect = JavaScript
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^<\\?([\\s\\S]+?)(?:\\?>|$)", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "^\\(([-\\w]+)(>=|<=|>|<)([^()<>]+)\\)$",
    dialect = JavaScript
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "^\\(([-\\w]+)(>=|<=|>|<)([^()<>]+)\\)$",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 10144usize,
        id: "2f6ea7800ea052ba",
        pattern: "^(for|while|if).*\\(.*\\)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/codegen/csharp.ts",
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
        index: 9542usize,
        id: "9683fdd73a047a74",
        pattern: "^(DIR|FILE|vector|(de|priority_)?queue|list|stack|(const_)?iterator|(multi)?(set|map)|bitset|u?(int|float)\\d*)\\b",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/manual/resources/prettify.js",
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
        index: 10145usize,
        id: "1ccd3ddd6cfe4633",
        pattern: "^(for|while|if|try).*\\(.*\\)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/codegen/javascript.ts",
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
        index: 9550usize,
        id: "0d7f613277ca265a",
        pattern: "^(Examples|Docs|Manual|Editor|Tests|Build|Global|TSL|WebGLRenderer|WebGPURenderer|Renderer|Scripts|Utils):\\s*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/utils/changelog.js",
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
        index: 11980usize,
        id: "ee1b33abee7c2cb5",
        pattern: "^\\d+\\.\\d+\\.\\d+-(nightly|rc|test|v8-canary)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/engine/runtime/node-resolver/src/parseNodeSpecifier.ts",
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
        index: 11979usize,
        id: "d1e9c51043979ba6",
        pattern: "^\\d+\\.\\d+\\.\\d+-(?:alpha|beta)-(.+)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright-core/src/tools/utils/socketConnection.ts",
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
        index: 12278usize,
        id: "aa773427f52ef2fe",
        pattern: "^\\s+at(?:(?:.jasmine-)|\\s+jasmine\\.buildExpectationResult)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/jest-message-util/src/index.ts",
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
        index: 12257usize,
        id: "f8cc9347bffbb444",
        pattern: "^\\s+(?:!\\s+cache-control\\s*$|cache-control\\s*:)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/integrations/cloudflare/src/utils/headers.ts",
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
        index: 9231usize,
        id: "d42a1d53a84e57df",
        pattern: "^(?:\\w| )+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/events/error.ts",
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
        index: 8699usize,
        id: "f459c24d7994be3f",
        pattern: "^#{4} (.*?)\\((#\\d{4,}|\\[#\\d{4,}\\])",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/scripts/lint-changelog.js",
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
        index: 10106usize,
        id: "46c7378b2d32034c",
        pattern: "^(async )*function(\\(|\\s)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/puppeteer/puppeteer/blob/18d58ff50af8075115c1c15916c97c16fac45796/packages/puppeteer-core/src/util/Function.ts",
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
        index: 9184usize,
        id: "3d22f0c73bde295e",
        pattern: "^(?:\\/|\\*)*\\s*@(ts-expect-error|ts-ignore)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/TypeScript/blob/5739027c9a7df24e27123f453a50c011b37717b6/packages/typescript/src/ast/scanner.ts",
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
        index: 12108usize,
        id: "f4ed40a27e47a025",
        pattern: "^\\s*(at|in)\\s.+(:\\d+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/parcel-bundler/parcel/blob/59484858a1a0bcbb71f74088956bb437a2db6505/packages/utils/error-overlay/src/utils/parser.js",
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
        index: 12237usize,
        id: "d8eb5333084b8a37",
        pattern: "^\\s*import\\b[\\s\\S]*?(?:from\\s+['\"][^'\"]*['\"]|['\"][^'\"]*['\"]);?\\s*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/integrations/cloudflare/src/rolldown-plugin-astro-frontmatter.ts",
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
        index: 12229usize,
        id: "dd70fe08c5b29acf",
        pattern: "^\\s*export\\s+const\\s+prerender\\s*=\\s*(true|false);?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/core/routing/prerender.ts",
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
        index: 12204usize,
        id: "71ed56096df524da",
        pattern: "^\\s*\\[\\s*(-?(?:\\d*\\.?\\d+[a-z%]*|∞))\\s*,\\s*(-?(?:\\d*\\.?\\d+[a-z%]*|∞))\\s*\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/tooling/generate-css-data.js",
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
        index: 12222usize,
        id: "06c0225c6b395ecb",
        pattern: "^\\s*cssmodules-pure-no-check(?:\\s|$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/CssParser.js",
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
        index: 12221usize,
        id: "5ab6f5a28e4413a3",
        pattern: "^\\s*cssmodules-pure-ignore(?:\\s|$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/CssParser.js",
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
        index: 12062usize,
        id: "94e4906f3ad184c4",
        pattern: "^\\s*(?:eslint|jshint\\s+|jslint\\s+|istanbul\\s+|globals?\\s+|exported\\s+|jscs)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/utils/ast-utils.js",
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
        index: 12060usize,
        id: "836f2b5a9091dedb",
        pattern: "^\\s*(?:author|user):\\s*@?([^\\s]+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/.changeset/changelog-generator.mjs",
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
        index: 12067usize,
        id: "703cfc03177042be",
        pattern: "^\\s*(?:pr|pull|pull\\s+request):\\s*#?(\\d+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/.changeset/changelog-generator.mjs",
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
        index: 9151usize,
        id: "138d62de99d7ca60",
        pattern: "^(?:[^\\\\]|\\\\.)*\\\\(?:[1-9]|0\\d)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/utils/ast-utils.js",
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
        index: 9251usize,
        id: "47af72d20b5c302a",
        pattern: "^(?:const |in |out )*(\\w+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/integrations/svelte/src/editor.cts",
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
        index: 10109usize,
        id: "06670c553cd5baf0",
        pattern: "^(async)?\\s*function(\\s|\\()",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright-core/src/server/javascript.ts",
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
        index: 10963usize,
        id: "360320b9f0b3cd21",
        pattern: "^[+-]?(?:\\d+\\.?\\d*|\\.\\d+)$",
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
        index: 10964usize,
        id: "b00b009e90b63365",
        pattern: "^[+-]?(?:\\d+\\.?\\d*|\\.\\d+)%?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/syntax.js",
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
        index: 10967usize,
        id: "a8a28535b6171096",
        pattern: "^[+-]?(?:\\d+\\.?\\d*|\\.\\d+)(?:s|ms)$",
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
        index: 10340usize,
        id: "6a3eda3b2e833b3a",
        pattern: "^-?(\\d+|\\.\\d+)(.*?)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/tailwindcss/src/utils/replace-shadow-colors.ts",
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
        index: 9322usize,
        id: "4facd7e911595fd4",
        pattern: "^(?:view-source:)?(?:chrome|edge):\\/*([^/?#]+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright-core/src/server/chromium/crPage.ts",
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
        index: 10562usize,
        id: "9d55dae5c2dfa5b2",
        pattern: "^<%([\\s\\S]+?)(?:%>|$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/manual/resources/prettify.js",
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
        index: 10584usize,
        id: "aa4e38cebe31e07c",
        pattern: "^<\\?([\\s\\S]+?)(?:\\?>|$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/manual/resources/prettify.js",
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
        index: 11726usize,
        id: "c8cf1c1b06429d26",
        pattern: "^\\(([-\\w]+)(>=|<=|>|<)([^()<>]+)\\)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/syntax.js",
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
    fn setup_native_2f6ea7800ea052ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2F6EA7800EA052BA,
        GROUP_NAME,
        "count_javascript_for_while_if_2f6ea7800ea052ba"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2f6ea7800ea052ba)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2f6ea7800ea052ba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2f6ea7800ea052ba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2f6ea7800ea052ba)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2f6ea7800ea052ba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2f6ea7800ea052ba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2f6ea7800ea052ba)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2f6ea7800ea052ba)]
    #[bench::space_run(args = (8usize), setup = setup_native_2f6ea7800ea052ba)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2f6ea7800ea052ba)]
    #[bench::alternating(args = (10usize), setup = setup_native_2f6ea7800ea052ba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2f6ea7800ea052ba)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2f6ea7800ea052ba)]
    fn native_2f6ea7800ea052ba(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2f6ea7800ea052ba"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2f6ea7800ea052ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2F6EA7800EA052BA,
        GROUP_NAME,
        "count_rust_for_while_if_2f6ea7800ea052ba"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2f6ea7800ea052ba)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2f6ea7800ea052ba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2f6ea7800ea052ba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2f6ea7800ea052ba)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2f6ea7800ea052ba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2f6ea7800ea052ba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2f6ea7800ea052ba)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2f6ea7800ea052ba)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2f6ea7800ea052ba)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2f6ea7800ea052ba)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2f6ea7800ea052ba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2f6ea7800ea052ba)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2f6ea7800ea052ba)]
    fn rust_2f6ea7800ea052ba(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2f6ea7800ea052ba"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2f6ea7800ea052ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2F6EA7800EA052BA,
        GROUP_NAME,
        "count_rust_for_while_if_2f6ea7800ea052ba"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2f6ea7800ea052ba)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2f6ea7800ea052ba)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2f6ea7800ea052ba)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2f6ea7800ea052ba)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2f6ea7800ea052ba)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2f6ea7800ea052ba)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2f6ea7800ea052ba)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2f6ea7800ea052ba)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2f6ea7800ea052ba)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2f6ea7800ea052ba)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2f6ea7800ea052ba)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2f6ea7800ea052ba)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2f6ea7800ea052ba)]
    fn reference_2f6ea7800ea052ba(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2f6ea7800ea052ba"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9683fdd73a047a74(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9683FDD73A047A74,
        GROUP_NAME,
        "count_javascript_dir_file_vector_de_9683fdd73a047a74"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9683fdd73a047a74)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9683fdd73a047a74)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9683fdd73a047a74)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9683fdd73a047a74)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9683fdd73a047a74)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9683fdd73a047a74)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9683fdd73a047a74)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9683fdd73a047a74)]
    #[bench::space_run(args = (8usize), setup = setup_native_9683fdd73a047a74)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9683fdd73a047a74)]
    #[bench::alternating(args = (10usize), setup = setup_native_9683fdd73a047a74)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9683fdd73a047a74)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9683fdd73a047a74)]
    fn native_9683fdd73a047a74(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9683fdd73a047a74"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9683fdd73a047a74(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9683FDD73A047A74,
        GROUP_NAME,
        "count_rust_dir_file_vector_de_9683fdd73a047a74"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9683fdd73a047a74)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9683fdd73a047a74)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9683fdd73a047a74)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9683fdd73a047a74)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9683fdd73a047a74)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9683fdd73a047a74)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9683fdd73a047a74)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9683fdd73a047a74)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9683fdd73a047a74)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9683fdd73a047a74)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9683fdd73a047a74)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9683fdd73a047a74)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9683fdd73a047a74)]
    fn rust_9683fdd73a047a74(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9683fdd73a047a74"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9683fdd73a047a74(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9683FDD73A047A74,
        GROUP_NAME,
        "count_rust_dir_file_vector_de_9683fdd73a047a74"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9683fdd73a047a74)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9683fdd73a047a74)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9683fdd73a047a74)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9683fdd73a047a74)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9683fdd73a047a74)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9683fdd73a047a74)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9683fdd73a047a74)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9683fdd73a047a74)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9683fdd73a047a74)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9683fdd73a047a74)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9683fdd73a047a74)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9683fdd73a047a74)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9683fdd73a047a74)]
    fn reference_9683fdd73a047a74(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9683fdd73a047a74"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1ccd3ddd6cfe4633(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1CCD3DDD6CFE4633,
        GROUP_NAME,
        "count_javascript_for_while_if_try_1ccd3ddd6cfe4633"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1ccd3ddd6cfe4633)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1ccd3ddd6cfe4633)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1ccd3ddd6cfe4633)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1ccd3ddd6cfe4633)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1ccd3ddd6cfe4633)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1ccd3ddd6cfe4633)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1ccd3ddd6cfe4633)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1ccd3ddd6cfe4633)]
    #[bench::space_run(args = (8usize), setup = setup_native_1ccd3ddd6cfe4633)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1ccd3ddd6cfe4633)]
    #[bench::alternating(args = (10usize), setup = setup_native_1ccd3ddd6cfe4633)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1ccd3ddd6cfe4633)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1ccd3ddd6cfe4633)]
    fn native_1ccd3ddd6cfe4633(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1ccd3ddd6cfe4633"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1ccd3ddd6cfe4633(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1CCD3DDD6CFE4633,
        GROUP_NAME,
        "count_rust_for_while_if_try_1ccd3ddd6cfe4633"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1ccd3ddd6cfe4633)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1ccd3ddd6cfe4633)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1ccd3ddd6cfe4633)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1ccd3ddd6cfe4633)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1ccd3ddd6cfe4633)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1ccd3ddd6cfe4633)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1ccd3ddd6cfe4633)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1ccd3ddd6cfe4633)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1ccd3ddd6cfe4633)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1ccd3ddd6cfe4633)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1ccd3ddd6cfe4633)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1ccd3ddd6cfe4633)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1ccd3ddd6cfe4633)]
    fn rust_1ccd3ddd6cfe4633(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1ccd3ddd6cfe4633"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1ccd3ddd6cfe4633(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1CCD3DDD6CFE4633,
        GROUP_NAME,
        "count_rust_for_while_if_try_1ccd3ddd6cfe4633"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1ccd3ddd6cfe4633)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1ccd3ddd6cfe4633)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1ccd3ddd6cfe4633)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1ccd3ddd6cfe4633)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1ccd3ddd6cfe4633)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1ccd3ddd6cfe4633)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1ccd3ddd6cfe4633)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1ccd3ddd6cfe4633)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1ccd3ddd6cfe4633)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1ccd3ddd6cfe4633)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1ccd3ddd6cfe4633)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1ccd3ddd6cfe4633)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1ccd3ddd6cfe4633)]
    fn reference_1ccd3ddd6cfe4633(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1ccd3ddd6cfe4633"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0d7f613277ca265a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0D7F613277CA265A,
        GROUP_NAME,
        "count_javascript_examples_docs_manual_editor_0d7f613277ca265a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0d7f613277ca265a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0d7f613277ca265a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0d7f613277ca265a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0d7f613277ca265a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0d7f613277ca265a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0d7f613277ca265a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0d7f613277ca265a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0d7f613277ca265a)]
    #[bench::space_run(args = (8usize), setup = setup_native_0d7f613277ca265a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0d7f613277ca265a)]
    #[bench::alternating(args = (10usize), setup = setup_native_0d7f613277ca265a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0d7f613277ca265a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0d7f613277ca265a)]
    fn native_0d7f613277ca265a(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0d7f613277ca265a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0d7f613277ca265a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0D7F613277CA265A,
        GROUP_NAME,
        "count_rust_examples_docs_manual_editor_0d7f613277ca265a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0d7f613277ca265a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0d7f613277ca265a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0d7f613277ca265a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0d7f613277ca265a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0d7f613277ca265a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0d7f613277ca265a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0d7f613277ca265a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0d7f613277ca265a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0d7f613277ca265a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0d7f613277ca265a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0d7f613277ca265a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0d7f613277ca265a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0d7f613277ca265a)]
    fn rust_0d7f613277ca265a(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0d7f613277ca265a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0d7f613277ca265a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0D7F613277CA265A,
        GROUP_NAME,
        "count_rust_examples_docs_manual_editor_0d7f613277ca265a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0d7f613277ca265a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0d7f613277ca265a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0d7f613277ca265a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0d7f613277ca265a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0d7f613277ca265a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0d7f613277ca265a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0d7f613277ca265a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0d7f613277ca265a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0d7f613277ca265a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0d7f613277ca265a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0d7f613277ca265a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0d7f613277ca265a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0d7f613277ca265a)]
    fn reference_0d7f613277ca265a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0d7f613277ca265a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ee1b33abee7c2cb5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EE1B33ABEE7C2CB5,
        GROUP_NAME,
        "count_javascript_d_d_d_nightly_ee1b33abee7c2cb5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ee1b33abee7c2cb5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ee1b33abee7c2cb5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ee1b33abee7c2cb5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ee1b33abee7c2cb5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ee1b33abee7c2cb5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ee1b33abee7c2cb5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ee1b33abee7c2cb5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ee1b33abee7c2cb5)]
    #[bench::space_run(args = (8usize), setup = setup_native_ee1b33abee7c2cb5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ee1b33abee7c2cb5)]
    #[bench::alternating(args = (10usize), setup = setup_native_ee1b33abee7c2cb5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ee1b33abee7c2cb5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ee1b33abee7c2cb5)]
    fn native_ee1b33abee7c2cb5(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ee1b33abee7c2cb5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ee1b33abee7c2cb5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EE1B33ABEE7C2CB5,
        GROUP_NAME,
        "count_rust_d_d_d_nightly_ee1b33abee7c2cb5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ee1b33abee7c2cb5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ee1b33abee7c2cb5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ee1b33abee7c2cb5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ee1b33abee7c2cb5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ee1b33abee7c2cb5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ee1b33abee7c2cb5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ee1b33abee7c2cb5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ee1b33abee7c2cb5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ee1b33abee7c2cb5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ee1b33abee7c2cb5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ee1b33abee7c2cb5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ee1b33abee7c2cb5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ee1b33abee7c2cb5)]
    fn rust_ee1b33abee7c2cb5(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ee1b33abee7c2cb5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ee1b33abee7c2cb5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EE1B33ABEE7C2CB5,
        GROUP_NAME,
        "count_rust_d_d_d_nightly_ee1b33abee7c2cb5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ee1b33abee7c2cb5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ee1b33abee7c2cb5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ee1b33abee7c2cb5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ee1b33abee7c2cb5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ee1b33abee7c2cb5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ee1b33abee7c2cb5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ee1b33abee7c2cb5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ee1b33abee7c2cb5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ee1b33abee7c2cb5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ee1b33abee7c2cb5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ee1b33abee7c2cb5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ee1b33abee7c2cb5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ee1b33abee7c2cb5)]
    fn reference_ee1b33abee7c2cb5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ee1b33abee7c2cb5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d1e9c51043979ba6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D1E9C51043979BA6,
        GROUP_NAME,
        "count_javascript_d_d_d_alpha_d1e9c51043979ba6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d1e9c51043979ba6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d1e9c51043979ba6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d1e9c51043979ba6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d1e9c51043979ba6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d1e9c51043979ba6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d1e9c51043979ba6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d1e9c51043979ba6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d1e9c51043979ba6)]
    #[bench::space_run(args = (8usize), setup = setup_native_d1e9c51043979ba6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d1e9c51043979ba6)]
    #[bench::alternating(args = (10usize), setup = setup_native_d1e9c51043979ba6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d1e9c51043979ba6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d1e9c51043979ba6)]
    fn native_d1e9c51043979ba6(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d1e9c51043979ba6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d1e9c51043979ba6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D1E9C51043979BA6,
        GROUP_NAME,
        "count_rust_d_d_d_alpha_d1e9c51043979ba6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d1e9c51043979ba6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d1e9c51043979ba6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d1e9c51043979ba6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d1e9c51043979ba6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d1e9c51043979ba6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d1e9c51043979ba6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d1e9c51043979ba6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d1e9c51043979ba6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d1e9c51043979ba6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d1e9c51043979ba6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d1e9c51043979ba6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d1e9c51043979ba6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d1e9c51043979ba6)]
    fn rust_d1e9c51043979ba6(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d1e9c51043979ba6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d1e9c51043979ba6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D1E9C51043979BA6,
        GROUP_NAME,
        "count_rust_d_d_d_alpha_d1e9c51043979ba6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d1e9c51043979ba6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d1e9c51043979ba6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d1e9c51043979ba6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d1e9c51043979ba6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d1e9c51043979ba6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d1e9c51043979ba6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d1e9c51043979ba6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d1e9c51043979ba6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d1e9c51043979ba6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d1e9c51043979ba6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d1e9c51043979ba6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d1e9c51043979ba6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d1e9c51043979ba6)]
    fn reference_d1e9c51043979ba6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d1e9c51043979ba6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_aa773427f52ef2fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AA773427F52EF2FE,
        GROUP_NAME,
        "count_javascript_s_at_jasmine_s_aa773427f52ef2fe"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_aa773427f52ef2fe)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_aa773427f52ef2fe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_aa773427f52ef2fe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_aa773427f52ef2fe)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_aa773427f52ef2fe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_aa773427f52ef2fe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_aa773427f52ef2fe)]
    #[bench::zero_run(args = (7usize), setup = setup_native_aa773427f52ef2fe)]
    #[bench::space_run(args = (8usize), setup = setup_native_aa773427f52ef2fe)]
    #[bench::newline_run(args = (9usize), setup = setup_native_aa773427f52ef2fe)]
    #[bench::alternating(args = (10usize), setup = setup_native_aa773427f52ef2fe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_aa773427f52ef2fe)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_aa773427f52ef2fe)]
    fn native_aa773427f52ef2fe(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_aa773427f52ef2fe"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aa773427f52ef2fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AA773427F52EF2FE,
        GROUP_NAME,
        "count_rust_s_at_jasmine_s_aa773427f52ef2fe"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_aa773427f52ef2fe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aa773427f52ef2fe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aa773427f52ef2fe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aa773427f52ef2fe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aa773427f52ef2fe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aa773427f52ef2fe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aa773427f52ef2fe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aa773427f52ef2fe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aa773427f52ef2fe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aa773427f52ef2fe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aa773427f52ef2fe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aa773427f52ef2fe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aa773427f52ef2fe)]
    fn rust_aa773427f52ef2fe(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aa773427f52ef2fe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aa773427f52ef2fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AA773427F52EF2FE,
        GROUP_NAME,
        "count_rust_s_at_jasmine_s_aa773427f52ef2fe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aa773427f52ef2fe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aa773427f52ef2fe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aa773427f52ef2fe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aa773427f52ef2fe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aa773427f52ef2fe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aa773427f52ef2fe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aa773427f52ef2fe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aa773427f52ef2fe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aa773427f52ef2fe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aa773427f52ef2fe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aa773427f52ef2fe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aa773427f52ef2fe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aa773427f52ef2fe)]
    fn reference_aa773427f52ef2fe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aa773427f52ef2fe"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f8cc9347bffbb444(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F8CC9347BFFBB444,
        GROUP_NAME,
        "count_javascript_s_s_cache_control_f8cc9347bffbb444"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f8cc9347bffbb444)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f8cc9347bffbb444)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f8cc9347bffbb444)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f8cc9347bffbb444)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f8cc9347bffbb444)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f8cc9347bffbb444)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f8cc9347bffbb444)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f8cc9347bffbb444)]
    #[bench::space_run(args = (8usize), setup = setup_native_f8cc9347bffbb444)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f8cc9347bffbb444)]
    #[bench::alternating(args = (10usize), setup = setup_native_f8cc9347bffbb444)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f8cc9347bffbb444)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f8cc9347bffbb444)]
    fn native_f8cc9347bffbb444(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f8cc9347bffbb444"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f8cc9347bffbb444(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F8CC9347BFFBB444,
        GROUP_NAME,
        "count_rust_s_s_cache_control_f8cc9347bffbb444"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f8cc9347bffbb444)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f8cc9347bffbb444)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f8cc9347bffbb444)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f8cc9347bffbb444)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f8cc9347bffbb444)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f8cc9347bffbb444)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f8cc9347bffbb444)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f8cc9347bffbb444)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f8cc9347bffbb444)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f8cc9347bffbb444)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f8cc9347bffbb444)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f8cc9347bffbb444)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f8cc9347bffbb444)]
    fn rust_f8cc9347bffbb444(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f8cc9347bffbb444"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f8cc9347bffbb444(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F8CC9347BFFBB444,
        GROUP_NAME,
        "count_rust_s_s_cache_control_f8cc9347bffbb444"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f8cc9347bffbb444)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f8cc9347bffbb444)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f8cc9347bffbb444)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f8cc9347bffbb444)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f8cc9347bffbb444)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f8cc9347bffbb444)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f8cc9347bffbb444)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f8cc9347bffbb444)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f8cc9347bffbb444)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f8cc9347bffbb444)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f8cc9347bffbb444)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f8cc9347bffbb444)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f8cc9347bffbb444)]
    fn reference_f8cc9347bffbb444(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f8cc9347bffbb444"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d42a1d53a84e57df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D42A1D53A84E57DF,
        GROUP_NAME,
        "count_javascript_w_d42a1d53a84e57df"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d42a1d53a84e57df)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d42a1d53a84e57df)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d42a1d53a84e57df)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d42a1d53a84e57df)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d42a1d53a84e57df)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d42a1d53a84e57df)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d42a1d53a84e57df)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d42a1d53a84e57df)]
    #[bench::space_run(args = (8usize), setup = setup_native_d42a1d53a84e57df)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d42a1d53a84e57df)]
    #[bench::alternating(args = (10usize), setup = setup_native_d42a1d53a84e57df)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d42a1d53a84e57df)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d42a1d53a84e57df)]
    fn native_d42a1d53a84e57df(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d42a1d53a84e57df"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d42a1d53a84e57df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D42A1D53A84E57DF, GROUP_NAME, "count_rust_w_d42a1d53a84e57df")]
    #[bench::empty(args = (0usize), setup = setup_rust_d42a1d53a84e57df)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d42a1d53a84e57df)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d42a1d53a84e57df)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d42a1d53a84e57df)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d42a1d53a84e57df)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d42a1d53a84e57df)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d42a1d53a84e57df)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d42a1d53a84e57df)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d42a1d53a84e57df)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d42a1d53a84e57df)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d42a1d53a84e57df)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d42a1d53a84e57df)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d42a1d53a84e57df)]
    fn rust_d42a1d53a84e57df(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d42a1d53a84e57df"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d42a1d53a84e57df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D42A1D53A84E57DF,
        GROUP_NAME,
        "count_rust_w_d42a1d53a84e57df"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d42a1d53a84e57df)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d42a1d53a84e57df)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d42a1d53a84e57df)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d42a1d53a84e57df)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d42a1d53a84e57df)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d42a1d53a84e57df)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d42a1d53a84e57df)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d42a1d53a84e57df)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d42a1d53a84e57df)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d42a1d53a84e57df)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d42a1d53a84e57df)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d42a1d53a84e57df)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d42a1d53a84e57df)]
    fn reference_d42a1d53a84e57df(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d42a1d53a84e57df"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f459c24d7994be3f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F459C24D7994BE3F,
        GROUP_NAME,
        "count_javascript_4_d_4_d_f459c24d7994be3f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f459c24d7994be3f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f459c24d7994be3f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f459c24d7994be3f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f459c24d7994be3f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f459c24d7994be3f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f459c24d7994be3f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f459c24d7994be3f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f459c24d7994be3f)]
    #[bench::space_run(args = (8usize), setup = setup_native_f459c24d7994be3f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f459c24d7994be3f)]
    #[bench::alternating(args = (10usize), setup = setup_native_f459c24d7994be3f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f459c24d7994be3f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f459c24d7994be3f)]
    fn native_f459c24d7994be3f(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f459c24d7994be3f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f459c24d7994be3f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F459C24D7994BE3F,
        GROUP_NAME,
        "count_rust_4_d_4_d_f459c24d7994be3f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f459c24d7994be3f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f459c24d7994be3f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f459c24d7994be3f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f459c24d7994be3f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f459c24d7994be3f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f459c24d7994be3f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f459c24d7994be3f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f459c24d7994be3f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f459c24d7994be3f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f459c24d7994be3f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f459c24d7994be3f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f459c24d7994be3f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f459c24d7994be3f)]
    fn rust_f459c24d7994be3f(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f459c24d7994be3f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f459c24d7994be3f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F459C24D7994BE3F,
        GROUP_NAME,
        "count_rust_4_d_4_d_f459c24d7994be3f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f459c24d7994be3f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f459c24d7994be3f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f459c24d7994be3f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f459c24d7994be3f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f459c24d7994be3f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f459c24d7994be3f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f459c24d7994be3f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f459c24d7994be3f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f459c24d7994be3f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f459c24d7994be3f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f459c24d7994be3f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f459c24d7994be3f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f459c24d7994be3f)]
    fn reference_f459c24d7994be3f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f459c24d7994be3f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_46c7378b2d32034c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_46C7378B2D32034C,
        GROUP_NAME,
        "count_javascript_async_function_s_46c7378b2d32034c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_46c7378b2d32034c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_46c7378b2d32034c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_46c7378b2d32034c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_46c7378b2d32034c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_46c7378b2d32034c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_46c7378b2d32034c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_46c7378b2d32034c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_46c7378b2d32034c)]
    #[bench::space_run(args = (8usize), setup = setup_native_46c7378b2d32034c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_46c7378b2d32034c)]
    #[bench::alternating(args = (10usize), setup = setup_native_46c7378b2d32034c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_46c7378b2d32034c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_46c7378b2d32034c)]
    fn native_46c7378b2d32034c(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_46c7378b2d32034c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_46c7378b2d32034c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_46C7378B2D32034C,
        GROUP_NAME,
        "count_rust_async_function_s_46c7378b2d32034c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_46c7378b2d32034c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_46c7378b2d32034c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_46c7378b2d32034c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_46c7378b2d32034c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_46c7378b2d32034c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_46c7378b2d32034c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_46c7378b2d32034c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_46c7378b2d32034c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_46c7378b2d32034c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_46c7378b2d32034c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_46c7378b2d32034c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_46c7378b2d32034c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_46c7378b2d32034c)]
    fn rust_46c7378b2d32034c(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_46c7378b2d32034c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_46c7378b2d32034c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_46C7378B2D32034C,
        GROUP_NAME,
        "count_rust_async_function_s_46c7378b2d32034c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_46c7378b2d32034c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_46c7378b2d32034c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_46c7378b2d32034c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_46c7378b2d32034c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_46c7378b2d32034c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_46c7378b2d32034c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_46c7378b2d32034c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_46c7378b2d32034c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_46c7378b2d32034c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_46c7378b2d32034c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_46c7378b2d32034c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_46c7378b2d32034c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_46c7378b2d32034c)]
    fn reference_46c7378b2d32034c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_46c7378b2d32034c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3d22f0c73bde295e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3D22F0C73BDE295E,
        GROUP_NAME,
        "count_javascript_s_ts_expect_error_3d22f0c73bde295e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3d22f0c73bde295e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3d22f0c73bde295e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3d22f0c73bde295e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3d22f0c73bde295e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3d22f0c73bde295e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3d22f0c73bde295e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3d22f0c73bde295e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3d22f0c73bde295e)]
    #[bench::space_run(args = (8usize), setup = setup_native_3d22f0c73bde295e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3d22f0c73bde295e)]
    #[bench::alternating(args = (10usize), setup = setup_native_3d22f0c73bde295e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3d22f0c73bde295e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3d22f0c73bde295e)]
    fn native_3d22f0c73bde295e(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3d22f0c73bde295e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3d22f0c73bde295e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3D22F0C73BDE295E,
        GROUP_NAME,
        "count_rust_s_ts_expect_error_3d22f0c73bde295e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3d22f0c73bde295e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3d22f0c73bde295e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3d22f0c73bde295e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3d22f0c73bde295e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3d22f0c73bde295e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3d22f0c73bde295e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3d22f0c73bde295e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3d22f0c73bde295e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3d22f0c73bde295e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3d22f0c73bde295e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3d22f0c73bde295e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3d22f0c73bde295e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3d22f0c73bde295e)]
    fn rust_3d22f0c73bde295e(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3d22f0c73bde295e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3d22f0c73bde295e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3D22F0C73BDE295E,
        GROUP_NAME,
        "count_rust_s_ts_expect_error_3d22f0c73bde295e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3d22f0c73bde295e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3d22f0c73bde295e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3d22f0c73bde295e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3d22f0c73bde295e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3d22f0c73bde295e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3d22f0c73bde295e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3d22f0c73bde295e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3d22f0c73bde295e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3d22f0c73bde295e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3d22f0c73bde295e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3d22f0c73bde295e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3d22f0c73bde295e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3d22f0c73bde295e)]
    fn reference_3d22f0c73bde295e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3d22f0c73bde295e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f4ed40a27e47a025(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F4ED40A27E47A025,
        GROUP_NAME,
        "count_javascript_s_at_in_s_f4ed40a27e47a025"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f4ed40a27e47a025)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f4ed40a27e47a025)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f4ed40a27e47a025)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f4ed40a27e47a025)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f4ed40a27e47a025)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f4ed40a27e47a025)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f4ed40a27e47a025)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f4ed40a27e47a025)]
    #[bench::space_run(args = (8usize), setup = setup_native_f4ed40a27e47a025)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f4ed40a27e47a025)]
    #[bench::alternating(args = (10usize), setup = setup_native_f4ed40a27e47a025)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f4ed40a27e47a025)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f4ed40a27e47a025)]
    fn native_f4ed40a27e47a025(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f4ed40a27e47a025"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f4ed40a27e47a025(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F4ED40A27E47A025,
        GROUP_NAME,
        "count_rust_s_at_in_s_f4ed40a27e47a025"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f4ed40a27e47a025)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f4ed40a27e47a025)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f4ed40a27e47a025)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f4ed40a27e47a025)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f4ed40a27e47a025)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f4ed40a27e47a025)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f4ed40a27e47a025)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f4ed40a27e47a025)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f4ed40a27e47a025)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f4ed40a27e47a025)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f4ed40a27e47a025)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f4ed40a27e47a025)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f4ed40a27e47a025)]
    fn rust_f4ed40a27e47a025(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f4ed40a27e47a025"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f4ed40a27e47a025(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F4ED40A27E47A025,
        GROUP_NAME,
        "count_rust_s_at_in_s_f4ed40a27e47a025"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f4ed40a27e47a025)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f4ed40a27e47a025)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f4ed40a27e47a025)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f4ed40a27e47a025)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f4ed40a27e47a025)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f4ed40a27e47a025)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f4ed40a27e47a025)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f4ed40a27e47a025)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f4ed40a27e47a025)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f4ed40a27e47a025)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f4ed40a27e47a025)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f4ed40a27e47a025)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f4ed40a27e47a025)]
    fn reference_f4ed40a27e47a025(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f4ed40a27e47a025"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d8eb5333084b8a37(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D8EB5333084B8A37,
        GROUP_NAME,
        "count_javascript_s_import_b_s_d8eb5333084b8a37"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d8eb5333084b8a37)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d8eb5333084b8a37)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d8eb5333084b8a37)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d8eb5333084b8a37)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d8eb5333084b8a37)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d8eb5333084b8a37)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d8eb5333084b8a37)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d8eb5333084b8a37)]
    #[bench::space_run(args = (8usize), setup = setup_native_d8eb5333084b8a37)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d8eb5333084b8a37)]
    #[bench::alternating(args = (10usize), setup = setup_native_d8eb5333084b8a37)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d8eb5333084b8a37)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d8eb5333084b8a37)]
    fn native_d8eb5333084b8a37(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d8eb5333084b8a37"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d8eb5333084b8a37(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D8EB5333084B8A37,
        GROUP_NAME,
        "count_rust_s_import_b_s_d8eb5333084b8a37"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d8eb5333084b8a37)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d8eb5333084b8a37)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d8eb5333084b8a37)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d8eb5333084b8a37)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d8eb5333084b8a37)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d8eb5333084b8a37)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d8eb5333084b8a37)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d8eb5333084b8a37)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d8eb5333084b8a37)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d8eb5333084b8a37)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d8eb5333084b8a37)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d8eb5333084b8a37)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d8eb5333084b8a37)]
    fn rust_d8eb5333084b8a37(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d8eb5333084b8a37"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d8eb5333084b8a37(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D8EB5333084B8A37,
        GROUP_NAME,
        "count_rust_s_import_b_s_d8eb5333084b8a37"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d8eb5333084b8a37)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d8eb5333084b8a37)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d8eb5333084b8a37)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d8eb5333084b8a37)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d8eb5333084b8a37)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d8eb5333084b8a37)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d8eb5333084b8a37)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d8eb5333084b8a37)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d8eb5333084b8a37)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d8eb5333084b8a37)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d8eb5333084b8a37)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d8eb5333084b8a37)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d8eb5333084b8a37)]
    fn reference_d8eb5333084b8a37(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d8eb5333084b8a37"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dd70fe08c5b29acf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DD70FE08C5B29ACF,
        GROUP_NAME,
        "count_javascript_s_export_s_const_dd70fe08c5b29acf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dd70fe08c5b29acf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dd70fe08c5b29acf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dd70fe08c5b29acf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dd70fe08c5b29acf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dd70fe08c5b29acf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dd70fe08c5b29acf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dd70fe08c5b29acf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dd70fe08c5b29acf)]
    #[bench::space_run(args = (8usize), setup = setup_native_dd70fe08c5b29acf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dd70fe08c5b29acf)]
    #[bench::alternating(args = (10usize), setup = setup_native_dd70fe08c5b29acf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dd70fe08c5b29acf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dd70fe08c5b29acf)]
    fn native_dd70fe08c5b29acf(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dd70fe08c5b29acf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dd70fe08c5b29acf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DD70FE08C5B29ACF,
        GROUP_NAME,
        "count_rust_s_export_s_const_dd70fe08c5b29acf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dd70fe08c5b29acf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dd70fe08c5b29acf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dd70fe08c5b29acf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dd70fe08c5b29acf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dd70fe08c5b29acf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dd70fe08c5b29acf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dd70fe08c5b29acf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dd70fe08c5b29acf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dd70fe08c5b29acf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dd70fe08c5b29acf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dd70fe08c5b29acf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dd70fe08c5b29acf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dd70fe08c5b29acf)]
    fn rust_dd70fe08c5b29acf(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dd70fe08c5b29acf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dd70fe08c5b29acf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DD70FE08C5B29ACF,
        GROUP_NAME,
        "count_rust_s_export_s_const_dd70fe08c5b29acf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dd70fe08c5b29acf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dd70fe08c5b29acf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dd70fe08c5b29acf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dd70fe08c5b29acf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dd70fe08c5b29acf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dd70fe08c5b29acf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dd70fe08c5b29acf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dd70fe08c5b29acf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dd70fe08c5b29acf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dd70fe08c5b29acf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dd70fe08c5b29acf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dd70fe08c5b29acf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dd70fe08c5b29acf)]
    fn reference_dd70fe08c5b29acf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dd70fe08c5b29acf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_71ed56096df524da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_71ED56096DF524DA,
        GROUP_NAME,
        "count_javascript_s_s_d_d_71ed56096df524da"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_71ed56096df524da)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_71ed56096df524da)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_71ed56096df524da)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_71ed56096df524da)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_71ed56096df524da)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_71ed56096df524da)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_71ed56096df524da)]
    #[bench::zero_run(args = (7usize), setup = setup_native_71ed56096df524da)]
    #[bench::space_run(args = (8usize), setup = setup_native_71ed56096df524da)]
    #[bench::newline_run(args = (9usize), setup = setup_native_71ed56096df524da)]
    #[bench::alternating(args = (10usize), setup = setup_native_71ed56096df524da)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_71ed56096df524da)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_71ed56096df524da)]
    fn native_71ed56096df524da(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_71ed56096df524da"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_71ed56096df524da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_71ED56096DF524DA,
        GROUP_NAME,
        "count_rust_s_s_d_d_71ed56096df524da"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_71ed56096df524da)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_71ed56096df524da)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_71ed56096df524da)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_71ed56096df524da)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_71ed56096df524da)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_71ed56096df524da)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_71ed56096df524da)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_71ed56096df524da)]
    #[bench::space_run(args = (8usize), setup = setup_rust_71ed56096df524da)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_71ed56096df524da)]
    #[bench::alternating(args = (10usize), setup = setup_rust_71ed56096df524da)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_71ed56096df524da)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_71ed56096df524da)]
    fn rust_71ed56096df524da(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_71ed56096df524da"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_71ed56096df524da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_71ED56096DF524DA,
        GROUP_NAME,
        "count_rust_s_s_d_d_71ed56096df524da"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_71ed56096df524da)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_71ed56096df524da)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_71ed56096df524da)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_71ed56096df524da)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_71ed56096df524da)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_71ed56096df524da)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_71ed56096df524da)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_71ed56096df524da)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_71ed56096df524da)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_71ed56096df524da)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_71ed56096df524da)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_71ed56096df524da)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_71ed56096df524da)]
    fn reference_71ed56096df524da(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_71ed56096df524da"
        );
        std::hint::black_box(result)
    }
    fn setup_native_06c0225c6b395ecb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_06C0225C6B395ECB,
        GROUP_NAME,
        "count_javascript_s_cssmodules_pure_no_06c0225c6b395ecb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_06c0225c6b395ecb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_06c0225c6b395ecb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_06c0225c6b395ecb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_06c0225c6b395ecb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_06c0225c6b395ecb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_06c0225c6b395ecb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_06c0225c6b395ecb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_06c0225c6b395ecb)]
    #[bench::space_run(args = (8usize), setup = setup_native_06c0225c6b395ecb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_06c0225c6b395ecb)]
    #[bench::alternating(args = (10usize), setup = setup_native_06c0225c6b395ecb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_06c0225c6b395ecb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_06c0225c6b395ecb)]
    fn native_06c0225c6b395ecb(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_06c0225c6b395ecb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_06c0225c6b395ecb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_06C0225C6B395ECB,
        GROUP_NAME,
        "count_rust_s_cssmodules_pure_no_06c0225c6b395ecb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_06c0225c6b395ecb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_06c0225c6b395ecb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_06c0225c6b395ecb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_06c0225c6b395ecb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_06c0225c6b395ecb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_06c0225c6b395ecb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_06c0225c6b395ecb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_06c0225c6b395ecb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_06c0225c6b395ecb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_06c0225c6b395ecb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_06c0225c6b395ecb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_06c0225c6b395ecb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_06c0225c6b395ecb)]
    fn rust_06c0225c6b395ecb(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_06c0225c6b395ecb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_06c0225c6b395ecb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_06C0225C6B395ECB,
        GROUP_NAME,
        "count_rust_s_cssmodules_pure_no_06c0225c6b395ecb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_06c0225c6b395ecb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_06c0225c6b395ecb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_06c0225c6b395ecb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_06c0225c6b395ecb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_06c0225c6b395ecb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_06c0225c6b395ecb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_06c0225c6b395ecb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_06c0225c6b395ecb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_06c0225c6b395ecb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_06c0225c6b395ecb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_06c0225c6b395ecb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_06c0225c6b395ecb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_06c0225c6b395ecb)]
    fn reference_06c0225c6b395ecb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_06c0225c6b395ecb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5ab6f5a28e4413a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5AB6F5A28E4413A3,
        GROUP_NAME,
        "count_javascript_s_cssmodules_pure_ignore_5ab6f5a28e4413a3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5ab6f5a28e4413a3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5ab6f5a28e4413a3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5ab6f5a28e4413a3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5ab6f5a28e4413a3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5ab6f5a28e4413a3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5ab6f5a28e4413a3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5ab6f5a28e4413a3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5ab6f5a28e4413a3)]
    #[bench::space_run(args = (8usize), setup = setup_native_5ab6f5a28e4413a3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5ab6f5a28e4413a3)]
    #[bench::alternating(args = (10usize), setup = setup_native_5ab6f5a28e4413a3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5ab6f5a28e4413a3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5ab6f5a28e4413a3)]
    fn native_5ab6f5a28e4413a3(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5ab6f5a28e4413a3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5ab6f5a28e4413a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5AB6F5A28E4413A3,
        GROUP_NAME,
        "count_rust_s_cssmodules_pure_ignore_5ab6f5a28e4413a3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5ab6f5a28e4413a3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5ab6f5a28e4413a3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5ab6f5a28e4413a3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5ab6f5a28e4413a3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5ab6f5a28e4413a3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5ab6f5a28e4413a3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5ab6f5a28e4413a3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5ab6f5a28e4413a3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5ab6f5a28e4413a3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5ab6f5a28e4413a3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5ab6f5a28e4413a3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5ab6f5a28e4413a3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5ab6f5a28e4413a3)]
    fn rust_5ab6f5a28e4413a3(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5ab6f5a28e4413a3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5ab6f5a28e4413a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5AB6F5A28E4413A3,
        GROUP_NAME,
        "count_rust_s_cssmodules_pure_ignore_5ab6f5a28e4413a3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5ab6f5a28e4413a3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5ab6f5a28e4413a3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5ab6f5a28e4413a3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5ab6f5a28e4413a3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5ab6f5a28e4413a3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5ab6f5a28e4413a3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5ab6f5a28e4413a3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5ab6f5a28e4413a3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5ab6f5a28e4413a3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5ab6f5a28e4413a3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5ab6f5a28e4413a3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5ab6f5a28e4413a3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5ab6f5a28e4413a3)]
    fn reference_5ab6f5a28e4413a3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5ab6f5a28e4413a3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_94e4906f3ad184c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_94E4906F3AD184C4,
        GROUP_NAME,
        "count_javascript_s_eslint_jshint_s_94e4906f3ad184c4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_94e4906f3ad184c4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_94e4906f3ad184c4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_94e4906f3ad184c4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_94e4906f3ad184c4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_94e4906f3ad184c4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_94e4906f3ad184c4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_94e4906f3ad184c4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_94e4906f3ad184c4)]
    #[bench::space_run(args = (8usize), setup = setup_native_94e4906f3ad184c4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_94e4906f3ad184c4)]
    #[bench::alternating(args = (10usize), setup = setup_native_94e4906f3ad184c4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_94e4906f3ad184c4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_94e4906f3ad184c4)]
    fn native_94e4906f3ad184c4(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_94e4906f3ad184c4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_94e4906f3ad184c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_94E4906F3AD184C4,
        GROUP_NAME,
        "count_rust_s_eslint_jshint_s_94e4906f3ad184c4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_94e4906f3ad184c4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_94e4906f3ad184c4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_94e4906f3ad184c4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_94e4906f3ad184c4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_94e4906f3ad184c4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_94e4906f3ad184c4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_94e4906f3ad184c4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_94e4906f3ad184c4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_94e4906f3ad184c4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_94e4906f3ad184c4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_94e4906f3ad184c4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_94e4906f3ad184c4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_94e4906f3ad184c4)]
    fn rust_94e4906f3ad184c4(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_94e4906f3ad184c4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_94e4906f3ad184c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_94E4906F3AD184C4,
        GROUP_NAME,
        "count_rust_s_eslint_jshint_s_94e4906f3ad184c4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_94e4906f3ad184c4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_94e4906f3ad184c4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_94e4906f3ad184c4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_94e4906f3ad184c4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_94e4906f3ad184c4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_94e4906f3ad184c4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_94e4906f3ad184c4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_94e4906f3ad184c4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_94e4906f3ad184c4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_94e4906f3ad184c4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_94e4906f3ad184c4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_94e4906f3ad184c4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_94e4906f3ad184c4)]
    fn reference_94e4906f3ad184c4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_94e4906f3ad184c4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_836f2b5a9091dedb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_836F2B5A9091DEDB,
        GROUP_NAME,
        "count_javascript_s_author_user_s_836f2b5a9091dedb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_836f2b5a9091dedb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_836f2b5a9091dedb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_836f2b5a9091dedb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_836f2b5a9091dedb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_836f2b5a9091dedb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_836f2b5a9091dedb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_836f2b5a9091dedb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_836f2b5a9091dedb)]
    #[bench::space_run(args = (8usize), setup = setup_native_836f2b5a9091dedb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_836f2b5a9091dedb)]
    #[bench::alternating(args = (10usize), setup = setup_native_836f2b5a9091dedb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_836f2b5a9091dedb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_836f2b5a9091dedb)]
    fn native_836f2b5a9091dedb(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_836f2b5a9091dedb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_836f2b5a9091dedb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_836F2B5A9091DEDB,
        GROUP_NAME,
        "count_rust_s_author_user_s_836f2b5a9091dedb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_836f2b5a9091dedb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_836f2b5a9091dedb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_836f2b5a9091dedb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_836f2b5a9091dedb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_836f2b5a9091dedb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_836f2b5a9091dedb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_836f2b5a9091dedb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_836f2b5a9091dedb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_836f2b5a9091dedb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_836f2b5a9091dedb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_836f2b5a9091dedb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_836f2b5a9091dedb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_836f2b5a9091dedb)]
    fn rust_836f2b5a9091dedb(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_836f2b5a9091dedb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_836f2b5a9091dedb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_836F2B5A9091DEDB,
        GROUP_NAME,
        "count_rust_s_author_user_s_836f2b5a9091dedb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_836f2b5a9091dedb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_836f2b5a9091dedb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_836f2b5a9091dedb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_836f2b5a9091dedb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_836f2b5a9091dedb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_836f2b5a9091dedb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_836f2b5a9091dedb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_836f2b5a9091dedb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_836f2b5a9091dedb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_836f2b5a9091dedb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_836f2b5a9091dedb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_836f2b5a9091dedb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_836f2b5a9091dedb)]
    fn reference_836f2b5a9091dedb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_836f2b5a9091dedb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_703cfc03177042be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_703CFC03177042BE,
        GROUP_NAME,
        "count_javascript_s_pr_pull_pull_703cfc03177042be"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_703cfc03177042be)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_703cfc03177042be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_703cfc03177042be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_703cfc03177042be)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_703cfc03177042be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_703cfc03177042be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_703cfc03177042be)]
    #[bench::zero_run(args = (7usize), setup = setup_native_703cfc03177042be)]
    #[bench::space_run(args = (8usize), setup = setup_native_703cfc03177042be)]
    #[bench::newline_run(args = (9usize), setup = setup_native_703cfc03177042be)]
    #[bench::alternating(args = (10usize), setup = setup_native_703cfc03177042be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_703cfc03177042be)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_703cfc03177042be)]
    fn native_703cfc03177042be(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_703cfc03177042be"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_703cfc03177042be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_703CFC03177042BE,
        GROUP_NAME,
        "count_rust_s_pr_pull_pull_703cfc03177042be"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_703cfc03177042be)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_703cfc03177042be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_703cfc03177042be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_703cfc03177042be)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_703cfc03177042be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_703cfc03177042be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_703cfc03177042be)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_703cfc03177042be)]
    #[bench::space_run(args = (8usize), setup = setup_rust_703cfc03177042be)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_703cfc03177042be)]
    #[bench::alternating(args = (10usize), setup = setup_rust_703cfc03177042be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_703cfc03177042be)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_703cfc03177042be)]
    fn rust_703cfc03177042be(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_703cfc03177042be"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_703cfc03177042be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_703CFC03177042BE,
        GROUP_NAME,
        "count_rust_s_pr_pull_pull_703cfc03177042be"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_703cfc03177042be)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_703cfc03177042be)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_703cfc03177042be)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_703cfc03177042be)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_703cfc03177042be)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_703cfc03177042be)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_703cfc03177042be)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_703cfc03177042be)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_703cfc03177042be)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_703cfc03177042be)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_703cfc03177042be)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_703cfc03177042be)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_703cfc03177042be)]
    fn reference_703cfc03177042be(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_703cfc03177042be"
        );
        std::hint::black_box(result)
    }
    fn setup_native_138d62de99d7ca60(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_138D62DE99D7CA60,
        GROUP_NAME,
        "count_javascript_1_9_0_d_138d62de99d7ca60"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_138d62de99d7ca60)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_138d62de99d7ca60)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_138d62de99d7ca60)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_138d62de99d7ca60)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_138d62de99d7ca60)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_138d62de99d7ca60)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_138d62de99d7ca60)]
    #[bench::zero_run(args = (7usize), setup = setup_native_138d62de99d7ca60)]
    #[bench::space_run(args = (8usize), setup = setup_native_138d62de99d7ca60)]
    #[bench::newline_run(args = (9usize), setup = setup_native_138d62de99d7ca60)]
    #[bench::alternating(args = (10usize), setup = setup_native_138d62de99d7ca60)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_138d62de99d7ca60)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_138d62de99d7ca60)]
    fn native_138d62de99d7ca60(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_138d62de99d7ca60"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_138d62de99d7ca60(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_138D62DE99D7CA60,
        GROUP_NAME,
        "count_rust_1_9_0_d_138d62de99d7ca60"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_138d62de99d7ca60)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_138d62de99d7ca60)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_138d62de99d7ca60)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_138d62de99d7ca60)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_138d62de99d7ca60)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_138d62de99d7ca60)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_138d62de99d7ca60)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_138d62de99d7ca60)]
    #[bench::space_run(args = (8usize), setup = setup_rust_138d62de99d7ca60)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_138d62de99d7ca60)]
    #[bench::alternating(args = (10usize), setup = setup_rust_138d62de99d7ca60)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_138d62de99d7ca60)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_138d62de99d7ca60)]
    fn rust_138d62de99d7ca60(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_138d62de99d7ca60"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_138d62de99d7ca60(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_138D62DE99D7CA60,
        GROUP_NAME,
        "count_rust_1_9_0_d_138d62de99d7ca60"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_138d62de99d7ca60)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_138d62de99d7ca60)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_138d62de99d7ca60)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_138d62de99d7ca60)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_138d62de99d7ca60)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_138d62de99d7ca60)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_138d62de99d7ca60)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_138d62de99d7ca60)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_138d62de99d7ca60)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_138d62de99d7ca60)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_138d62de99d7ca60)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_138d62de99d7ca60)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_138d62de99d7ca60)]
    fn reference_138d62de99d7ca60(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_138d62de99d7ca60"
        );
        std::hint::black_box(result)
    }
    fn setup_native_47af72d20b5c302a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_47AF72D20B5C302A,
        GROUP_NAME,
        "count_javascript_const_in_out_w_47af72d20b5c302a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_47af72d20b5c302a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_47af72d20b5c302a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_47af72d20b5c302a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_47af72d20b5c302a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_47af72d20b5c302a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_47af72d20b5c302a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_47af72d20b5c302a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_47af72d20b5c302a)]
    #[bench::space_run(args = (8usize), setup = setup_native_47af72d20b5c302a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_47af72d20b5c302a)]
    #[bench::alternating(args = (10usize), setup = setup_native_47af72d20b5c302a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_47af72d20b5c302a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_47af72d20b5c302a)]
    fn native_47af72d20b5c302a(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_47af72d20b5c302a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_47af72d20b5c302a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_47AF72D20B5C302A,
        GROUP_NAME,
        "count_rust_const_in_out_w_47af72d20b5c302a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_47af72d20b5c302a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_47af72d20b5c302a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_47af72d20b5c302a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_47af72d20b5c302a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_47af72d20b5c302a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_47af72d20b5c302a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_47af72d20b5c302a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_47af72d20b5c302a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_47af72d20b5c302a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_47af72d20b5c302a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_47af72d20b5c302a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_47af72d20b5c302a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_47af72d20b5c302a)]
    fn rust_47af72d20b5c302a(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_47af72d20b5c302a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_47af72d20b5c302a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_47AF72D20B5C302A,
        GROUP_NAME,
        "count_rust_const_in_out_w_47af72d20b5c302a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_47af72d20b5c302a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_47af72d20b5c302a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_47af72d20b5c302a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_47af72d20b5c302a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_47af72d20b5c302a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_47af72d20b5c302a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_47af72d20b5c302a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_47af72d20b5c302a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_47af72d20b5c302a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_47af72d20b5c302a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_47af72d20b5c302a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_47af72d20b5c302a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_47af72d20b5c302a)]
    fn reference_47af72d20b5c302a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_47af72d20b5c302a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_06670c553cd5baf0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_06670C553CD5BAF0,
        GROUP_NAME,
        "count_javascript_async_s_function_s_06670c553cd5baf0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_06670c553cd5baf0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_06670c553cd5baf0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_06670c553cd5baf0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_06670c553cd5baf0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_06670c553cd5baf0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_06670c553cd5baf0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_06670c553cd5baf0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_06670c553cd5baf0)]
    #[bench::space_run(args = (8usize), setup = setup_native_06670c553cd5baf0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_06670c553cd5baf0)]
    #[bench::alternating(args = (10usize), setup = setup_native_06670c553cd5baf0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_06670c553cd5baf0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_06670c553cd5baf0)]
    fn native_06670c553cd5baf0(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_06670c553cd5baf0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_06670c553cd5baf0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_06670C553CD5BAF0,
        GROUP_NAME,
        "count_rust_async_s_function_s_06670c553cd5baf0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_06670c553cd5baf0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_06670c553cd5baf0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_06670c553cd5baf0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_06670c553cd5baf0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_06670c553cd5baf0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_06670c553cd5baf0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_06670c553cd5baf0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_06670c553cd5baf0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_06670c553cd5baf0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_06670c553cd5baf0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_06670c553cd5baf0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_06670c553cd5baf0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_06670c553cd5baf0)]
    fn rust_06670c553cd5baf0(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_06670c553cd5baf0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_06670c553cd5baf0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_06670C553CD5BAF0,
        GROUP_NAME,
        "count_rust_async_s_function_s_06670c553cd5baf0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_06670c553cd5baf0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_06670c553cd5baf0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_06670c553cd5baf0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_06670c553cd5baf0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_06670c553cd5baf0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_06670c553cd5baf0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_06670c553cd5baf0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_06670c553cd5baf0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_06670c553cd5baf0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_06670c553cd5baf0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_06670c553cd5baf0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_06670c553cd5baf0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_06670c553cd5baf0)]
    fn reference_06670c553cd5baf0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_06670c553cd5baf0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_360320b9f0b3cd21(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_360320B9F0B3CD21,
        GROUP_NAME,
        "count_javascript_d_d_d_360320b9f0b3cd21"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_360320b9f0b3cd21)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_360320b9f0b3cd21)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_360320b9f0b3cd21)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_360320b9f0b3cd21)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_360320b9f0b3cd21)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_360320b9f0b3cd21)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_360320b9f0b3cd21)]
    #[bench::zero_run(args = (7usize), setup = setup_native_360320b9f0b3cd21)]
    #[bench::space_run(args = (8usize), setup = setup_native_360320b9f0b3cd21)]
    #[bench::newline_run(args = (9usize), setup = setup_native_360320b9f0b3cd21)]
    #[bench::alternating(args = (10usize), setup = setup_native_360320b9f0b3cd21)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_360320b9f0b3cd21)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_360320b9f0b3cd21)]
    fn native_360320b9f0b3cd21(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_360320b9f0b3cd21"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_360320b9f0b3cd21(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_360320B9F0B3CD21, GROUP_NAME, "count_rust_d_d_d_360320b9f0b3cd21")]
    #[bench::empty(args = (0usize), setup = setup_rust_360320b9f0b3cd21)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_360320b9f0b3cd21)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_360320b9f0b3cd21)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_360320b9f0b3cd21)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_360320b9f0b3cd21)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_360320b9f0b3cd21)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_360320b9f0b3cd21)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_360320b9f0b3cd21)]
    #[bench::space_run(args = (8usize), setup = setup_rust_360320b9f0b3cd21)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_360320b9f0b3cd21)]
    #[bench::alternating(args = (10usize), setup = setup_rust_360320b9f0b3cd21)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_360320b9f0b3cd21)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_360320b9f0b3cd21)]
    fn rust_360320b9f0b3cd21(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_360320b9f0b3cd21"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_360320b9f0b3cd21(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_360320B9F0B3CD21,
        GROUP_NAME,
        "count_rust_d_d_d_360320b9f0b3cd21"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_360320b9f0b3cd21)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_360320b9f0b3cd21)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_360320b9f0b3cd21)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_360320b9f0b3cd21)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_360320b9f0b3cd21)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_360320b9f0b3cd21)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_360320b9f0b3cd21)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_360320b9f0b3cd21)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_360320b9f0b3cd21)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_360320b9f0b3cd21)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_360320b9f0b3cd21)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_360320b9f0b3cd21)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_360320b9f0b3cd21)]
    fn reference_360320b9f0b3cd21(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_360320b9f0b3cd21"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b00b009e90b63365(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B00B009E90B63365,
        GROUP_NAME,
        "count_javascript_d_d_d_b00b009e90b63365"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b00b009e90b63365)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b00b009e90b63365)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b00b009e90b63365)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b00b009e90b63365)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b00b009e90b63365)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b00b009e90b63365)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b00b009e90b63365)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b00b009e90b63365)]
    #[bench::space_run(args = (8usize), setup = setup_native_b00b009e90b63365)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b00b009e90b63365)]
    #[bench::alternating(args = (10usize), setup = setup_native_b00b009e90b63365)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b00b009e90b63365)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b00b009e90b63365)]
    fn native_b00b009e90b63365(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b00b009e90b63365"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b00b009e90b63365(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B00B009E90B63365, GROUP_NAME, "count_rust_d_d_d_b00b009e90b63365")]
    #[bench::empty(args = (0usize), setup = setup_rust_b00b009e90b63365)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b00b009e90b63365)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b00b009e90b63365)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b00b009e90b63365)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b00b009e90b63365)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b00b009e90b63365)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b00b009e90b63365)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b00b009e90b63365)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b00b009e90b63365)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b00b009e90b63365)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b00b009e90b63365)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b00b009e90b63365)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b00b009e90b63365)]
    fn rust_b00b009e90b63365(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b00b009e90b63365"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b00b009e90b63365(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B00B009E90B63365,
        GROUP_NAME,
        "count_rust_d_d_d_b00b009e90b63365"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b00b009e90b63365)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b00b009e90b63365)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b00b009e90b63365)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b00b009e90b63365)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b00b009e90b63365)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b00b009e90b63365)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b00b009e90b63365)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b00b009e90b63365)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b00b009e90b63365)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b00b009e90b63365)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b00b009e90b63365)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b00b009e90b63365)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b00b009e90b63365)]
    fn reference_b00b009e90b63365(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b00b009e90b63365"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a8a28535b6171096(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A8A28535B6171096,
        GROUP_NAME,
        "count_javascript_d_d_d_s_a8a28535b6171096"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a8a28535b6171096)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a8a28535b6171096)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a8a28535b6171096)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a8a28535b6171096)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a8a28535b6171096)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a8a28535b6171096)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a8a28535b6171096)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a8a28535b6171096)]
    #[bench::space_run(args = (8usize), setup = setup_native_a8a28535b6171096)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a8a28535b6171096)]
    #[bench::alternating(args = (10usize), setup = setup_native_a8a28535b6171096)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a8a28535b6171096)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a8a28535b6171096)]
    fn native_a8a28535b6171096(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a8a28535b6171096"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a8a28535b6171096(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A8A28535B6171096,
        GROUP_NAME,
        "count_rust_d_d_d_s_a8a28535b6171096"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a8a28535b6171096)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a8a28535b6171096)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a8a28535b6171096)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a8a28535b6171096)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a8a28535b6171096)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a8a28535b6171096)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a8a28535b6171096)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a8a28535b6171096)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a8a28535b6171096)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a8a28535b6171096)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a8a28535b6171096)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a8a28535b6171096)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a8a28535b6171096)]
    fn rust_a8a28535b6171096(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a8a28535b6171096"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a8a28535b6171096(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A8A28535B6171096,
        GROUP_NAME,
        "count_rust_d_d_d_s_a8a28535b6171096"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a8a28535b6171096)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a8a28535b6171096)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a8a28535b6171096)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a8a28535b6171096)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a8a28535b6171096)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a8a28535b6171096)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a8a28535b6171096)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a8a28535b6171096)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a8a28535b6171096)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a8a28535b6171096)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a8a28535b6171096)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a8a28535b6171096)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a8a28535b6171096)]
    fn reference_a8a28535b6171096(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a8a28535b6171096"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6a3eda3b2e833b3a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6A3EDA3B2E833B3A,
        GROUP_NAME,
        "count_javascript_d_d_6a3eda3b2e833b3a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6a3eda3b2e833b3a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6a3eda3b2e833b3a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6a3eda3b2e833b3a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6a3eda3b2e833b3a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6a3eda3b2e833b3a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6a3eda3b2e833b3a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6a3eda3b2e833b3a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6a3eda3b2e833b3a)]
    #[bench::space_run(args = (8usize), setup = setup_native_6a3eda3b2e833b3a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6a3eda3b2e833b3a)]
    #[bench::alternating(args = (10usize), setup = setup_native_6a3eda3b2e833b3a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6a3eda3b2e833b3a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6a3eda3b2e833b3a)]
    fn native_6a3eda3b2e833b3a(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6a3eda3b2e833b3a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6a3eda3b2e833b3a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6A3EDA3B2E833B3A, GROUP_NAME, "count_rust_d_d_6a3eda3b2e833b3a")]
    #[bench::empty(args = (0usize), setup = setup_rust_6a3eda3b2e833b3a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6a3eda3b2e833b3a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6a3eda3b2e833b3a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6a3eda3b2e833b3a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6a3eda3b2e833b3a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6a3eda3b2e833b3a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6a3eda3b2e833b3a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6a3eda3b2e833b3a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6a3eda3b2e833b3a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6a3eda3b2e833b3a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6a3eda3b2e833b3a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6a3eda3b2e833b3a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6a3eda3b2e833b3a)]
    fn rust_6a3eda3b2e833b3a(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6a3eda3b2e833b3a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6a3eda3b2e833b3a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6A3EDA3B2E833B3A,
        GROUP_NAME,
        "count_rust_d_d_6a3eda3b2e833b3a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6a3eda3b2e833b3a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6a3eda3b2e833b3a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6a3eda3b2e833b3a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6a3eda3b2e833b3a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6a3eda3b2e833b3a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6a3eda3b2e833b3a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6a3eda3b2e833b3a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6a3eda3b2e833b3a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6a3eda3b2e833b3a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6a3eda3b2e833b3a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6a3eda3b2e833b3a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6a3eda3b2e833b3a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6a3eda3b2e833b3a)]
    fn reference_6a3eda3b2e833b3a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6a3eda3b2e833b3a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4facd7e911595fd4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4FACD7E911595FD4,
        GROUP_NAME,
        "count_rust_view_source_chrome_edge_4facd7e911595fd4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4facd7e911595fd4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4facd7e911595fd4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4facd7e911595fd4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4facd7e911595fd4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4facd7e911595fd4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4facd7e911595fd4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4facd7e911595fd4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4facd7e911595fd4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4facd7e911595fd4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4facd7e911595fd4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4facd7e911595fd4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4facd7e911595fd4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4facd7e911595fd4)]
    fn rust_4facd7e911595fd4(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4facd7e911595fd4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4facd7e911595fd4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4FACD7E911595FD4,
        GROUP_NAME,
        "count_rust_view_source_chrome_edge_4facd7e911595fd4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4facd7e911595fd4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4facd7e911595fd4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4facd7e911595fd4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4facd7e911595fd4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4facd7e911595fd4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4facd7e911595fd4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4facd7e911595fd4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4facd7e911595fd4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4facd7e911595fd4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4facd7e911595fd4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4facd7e911595fd4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4facd7e911595fd4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4facd7e911595fd4)]
    fn reference_4facd7e911595fd4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4facd7e911595fd4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9d55dae5c2dfa5b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9D55DAE5C2DFA5B2,
        GROUP_NAME,
        "count_javascript_s_s_9d55dae5c2dfa5b2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9d55dae5c2dfa5b2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9d55dae5c2dfa5b2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9d55dae5c2dfa5b2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9d55dae5c2dfa5b2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9d55dae5c2dfa5b2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9d55dae5c2dfa5b2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9d55dae5c2dfa5b2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9d55dae5c2dfa5b2)]
    #[bench::space_run(args = (8usize), setup = setup_native_9d55dae5c2dfa5b2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9d55dae5c2dfa5b2)]
    #[bench::alternating(args = (10usize), setup = setup_native_9d55dae5c2dfa5b2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9d55dae5c2dfa5b2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9d55dae5c2dfa5b2)]
    fn native_9d55dae5c2dfa5b2(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9d55dae5c2dfa5b2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9d55dae5c2dfa5b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_9D55DAE5C2DFA5B2, GROUP_NAME, "count_rust_s_s_9d55dae5c2dfa5b2")]
    #[bench::empty(args = (0usize), setup = setup_rust_9d55dae5c2dfa5b2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9d55dae5c2dfa5b2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9d55dae5c2dfa5b2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9d55dae5c2dfa5b2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9d55dae5c2dfa5b2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9d55dae5c2dfa5b2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9d55dae5c2dfa5b2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9d55dae5c2dfa5b2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9d55dae5c2dfa5b2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9d55dae5c2dfa5b2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9d55dae5c2dfa5b2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9d55dae5c2dfa5b2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9d55dae5c2dfa5b2)]
    fn rust_9d55dae5c2dfa5b2(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9d55dae5c2dfa5b2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9d55dae5c2dfa5b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9D55DAE5C2DFA5B2,
        GROUP_NAME,
        "count_rust_s_s_9d55dae5c2dfa5b2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9d55dae5c2dfa5b2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9d55dae5c2dfa5b2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9d55dae5c2dfa5b2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9d55dae5c2dfa5b2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9d55dae5c2dfa5b2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9d55dae5c2dfa5b2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9d55dae5c2dfa5b2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9d55dae5c2dfa5b2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9d55dae5c2dfa5b2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9d55dae5c2dfa5b2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9d55dae5c2dfa5b2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9d55dae5c2dfa5b2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9d55dae5c2dfa5b2)]
    fn reference_9d55dae5c2dfa5b2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9d55dae5c2dfa5b2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_aa4e38cebe31e07c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AA4E38CEBE31E07C,
        GROUP_NAME,
        "count_javascript_s_s_aa4e38cebe31e07c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_aa4e38cebe31e07c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_aa4e38cebe31e07c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_aa4e38cebe31e07c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_aa4e38cebe31e07c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_aa4e38cebe31e07c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_aa4e38cebe31e07c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_aa4e38cebe31e07c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_aa4e38cebe31e07c)]
    #[bench::space_run(args = (8usize), setup = setup_native_aa4e38cebe31e07c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_aa4e38cebe31e07c)]
    #[bench::alternating(args = (10usize), setup = setup_native_aa4e38cebe31e07c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_aa4e38cebe31e07c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_aa4e38cebe31e07c)]
    fn native_aa4e38cebe31e07c(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_aa4e38cebe31e07c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aa4e38cebe31e07c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_AA4E38CEBE31E07C, GROUP_NAME, "count_rust_s_s_aa4e38cebe31e07c")]
    #[bench::empty(args = (0usize), setup = setup_rust_aa4e38cebe31e07c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aa4e38cebe31e07c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aa4e38cebe31e07c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aa4e38cebe31e07c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aa4e38cebe31e07c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aa4e38cebe31e07c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aa4e38cebe31e07c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aa4e38cebe31e07c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aa4e38cebe31e07c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aa4e38cebe31e07c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aa4e38cebe31e07c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aa4e38cebe31e07c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aa4e38cebe31e07c)]
    fn rust_aa4e38cebe31e07c(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aa4e38cebe31e07c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aa4e38cebe31e07c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AA4E38CEBE31E07C,
        GROUP_NAME,
        "count_rust_s_s_aa4e38cebe31e07c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aa4e38cebe31e07c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aa4e38cebe31e07c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aa4e38cebe31e07c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aa4e38cebe31e07c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aa4e38cebe31e07c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aa4e38cebe31e07c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aa4e38cebe31e07c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aa4e38cebe31e07c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aa4e38cebe31e07c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aa4e38cebe31e07c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aa4e38cebe31e07c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aa4e38cebe31e07c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aa4e38cebe31e07c)]
    fn reference_aa4e38cebe31e07c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aa4e38cebe31e07c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c8cf1c1b06429d26(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C8CF1C1B06429D26,
        GROUP_NAME,
        "count_javascript_w_c8cf1c1b06429d26"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c8cf1c1b06429d26)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c8cf1c1b06429d26)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c8cf1c1b06429d26)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c8cf1c1b06429d26)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c8cf1c1b06429d26)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c8cf1c1b06429d26)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c8cf1c1b06429d26)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c8cf1c1b06429d26)]
    #[bench::space_run(args = (8usize), setup = setup_native_c8cf1c1b06429d26)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c8cf1c1b06429d26)]
    #[bench::alternating(args = (10usize), setup = setup_native_c8cf1c1b06429d26)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c8cf1c1b06429d26)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c8cf1c1b06429d26)]
    fn native_c8cf1c1b06429d26(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c8cf1c1b06429d26"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c8cf1c1b06429d26(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C8CF1C1B06429D26, GROUP_NAME, "count_rust_w_c8cf1c1b06429d26")]
    #[bench::empty(args = (0usize), setup = setup_rust_c8cf1c1b06429d26)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c8cf1c1b06429d26)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c8cf1c1b06429d26)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c8cf1c1b06429d26)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c8cf1c1b06429d26)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c8cf1c1b06429d26)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c8cf1c1b06429d26)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c8cf1c1b06429d26)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c8cf1c1b06429d26)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c8cf1c1b06429d26)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c8cf1c1b06429d26)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c8cf1c1b06429d26)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c8cf1c1b06429d26)]
    fn rust_c8cf1c1b06429d26(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c8cf1c1b06429d26"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c8cf1c1b06429d26(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C8CF1C1B06429D26,
        GROUP_NAME,
        "count_rust_w_c8cf1c1b06429d26"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c8cf1c1b06429d26)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c8cf1c1b06429d26)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c8cf1c1b06429d26)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c8cf1c1b06429d26)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c8cf1c1b06429d26)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c8cf1c1b06429d26)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c8cf1c1b06429d26)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c8cf1c1b06429d26)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c8cf1c1b06429d26)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c8cf1c1b06429d26)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c8cf1c1b06429d26)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c8cf1c1b06429d26)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c8cf1c1b06429d26)]
    fn reference_c8cf1c1b06429d26(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c8cf1c1b06429d26"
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
                criterion::BenchmarkId::new(NATIVE_2F6EA7800EA052BA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2f6ea7800ea052ba(regime);
                    bencher.iter(|| native_2f6ea7800ea052ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2F6EA7800EA052BA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2f6ea7800ea052ba(regime);
                    bencher.iter(|| rust_2f6ea7800ea052ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2F6EA7800EA052BA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2f6ea7800ea052ba(regime);
                    bencher.iter(|| reference_2f6ea7800ea052ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9683FDD73A047A74.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9683fdd73a047a74(regime);
                    bencher.iter(|| native_9683fdd73a047a74(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9683FDD73A047A74.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9683fdd73a047a74(regime);
                    bencher.iter(|| rust_9683fdd73a047a74(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9683FDD73A047A74.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9683fdd73a047a74(regime);
                    bencher.iter(|| reference_9683fdd73a047a74(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1CCD3DDD6CFE4633.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1ccd3ddd6cfe4633(regime);
                    bencher.iter(|| native_1ccd3ddd6cfe4633(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1CCD3DDD6CFE4633.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1ccd3ddd6cfe4633(regime);
                    bencher.iter(|| rust_1ccd3ddd6cfe4633(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1CCD3DDD6CFE4633.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1ccd3ddd6cfe4633(regime);
                    bencher.iter(|| reference_1ccd3ddd6cfe4633(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0D7F613277CA265A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0d7f613277ca265a(regime);
                    bencher.iter(|| native_0d7f613277ca265a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0D7F613277CA265A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0d7f613277ca265a(regime);
                    bencher.iter(|| rust_0d7f613277ca265a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0D7F613277CA265A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0d7f613277ca265a(regime);
                    bencher.iter(|| reference_0d7f613277ca265a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EE1B33ABEE7C2CB5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ee1b33abee7c2cb5(regime);
                    bencher.iter(|| native_ee1b33abee7c2cb5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EE1B33ABEE7C2CB5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ee1b33abee7c2cb5(regime);
                    bencher.iter(|| rust_ee1b33abee7c2cb5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EE1B33ABEE7C2CB5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ee1b33abee7c2cb5(regime);
                    bencher.iter(|| reference_ee1b33abee7c2cb5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D1E9C51043979BA6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d1e9c51043979ba6(regime);
                    bencher.iter(|| native_d1e9c51043979ba6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D1E9C51043979BA6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d1e9c51043979ba6(regime);
                    bencher.iter(|| rust_d1e9c51043979ba6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D1E9C51043979BA6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d1e9c51043979ba6(regime);
                    bencher.iter(|| reference_d1e9c51043979ba6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AA773427F52EF2FE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_aa773427f52ef2fe(regime);
                    bencher.iter(|| native_aa773427f52ef2fe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AA773427F52EF2FE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aa773427f52ef2fe(regime);
                    bencher.iter(|| rust_aa773427f52ef2fe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AA773427F52EF2FE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aa773427f52ef2fe(regime);
                    bencher.iter(|| reference_aa773427f52ef2fe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F8CC9347BFFBB444.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f8cc9347bffbb444(regime);
                    bencher.iter(|| native_f8cc9347bffbb444(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F8CC9347BFFBB444.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f8cc9347bffbb444(regime);
                    bencher.iter(|| rust_f8cc9347bffbb444(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F8CC9347BFFBB444.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f8cc9347bffbb444(regime);
                    bencher.iter(|| reference_f8cc9347bffbb444(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D42A1D53A84E57DF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d42a1d53a84e57df(regime);
                    bencher.iter(|| native_d42a1d53a84e57df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D42A1D53A84E57DF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d42a1d53a84e57df(regime);
                    bencher.iter(|| rust_d42a1d53a84e57df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D42A1D53A84E57DF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d42a1d53a84e57df(regime);
                    bencher.iter(|| reference_d42a1d53a84e57df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F459C24D7994BE3F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f459c24d7994be3f(regime);
                    bencher.iter(|| native_f459c24d7994be3f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F459C24D7994BE3F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f459c24d7994be3f(regime);
                    bencher.iter(|| rust_f459c24d7994be3f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F459C24D7994BE3F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f459c24d7994be3f(regime);
                    bencher.iter(|| reference_f459c24d7994be3f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_46C7378B2D32034C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_46c7378b2d32034c(regime);
                    bencher.iter(|| native_46c7378b2d32034c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_46C7378B2D32034C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_46c7378b2d32034c(regime);
                    bencher.iter(|| rust_46c7378b2d32034c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_46C7378B2D32034C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_46c7378b2d32034c(regime);
                    bencher.iter(|| reference_46c7378b2d32034c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3D22F0C73BDE295E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3d22f0c73bde295e(regime);
                    bencher.iter(|| native_3d22f0c73bde295e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3D22F0C73BDE295E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3d22f0c73bde295e(regime);
                    bencher.iter(|| rust_3d22f0c73bde295e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3D22F0C73BDE295E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3d22f0c73bde295e(regime);
                    bencher.iter(|| reference_3d22f0c73bde295e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F4ED40A27E47A025.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f4ed40a27e47a025(regime);
                    bencher.iter(|| native_f4ed40a27e47a025(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F4ED40A27E47A025.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f4ed40a27e47a025(regime);
                    bencher.iter(|| rust_f4ed40a27e47a025(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F4ED40A27E47A025.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f4ed40a27e47a025(regime);
                    bencher.iter(|| reference_f4ed40a27e47a025(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D8EB5333084B8A37.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d8eb5333084b8a37(regime);
                    bencher.iter(|| native_d8eb5333084b8a37(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D8EB5333084B8A37.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d8eb5333084b8a37(regime);
                    bencher.iter(|| rust_d8eb5333084b8a37(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D8EB5333084B8A37.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d8eb5333084b8a37(regime);
                    bencher.iter(|| reference_d8eb5333084b8a37(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DD70FE08C5B29ACF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dd70fe08c5b29acf(regime);
                    bencher.iter(|| native_dd70fe08c5b29acf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DD70FE08C5B29ACF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dd70fe08c5b29acf(regime);
                    bencher.iter(|| rust_dd70fe08c5b29acf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DD70FE08C5B29ACF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dd70fe08c5b29acf(regime);
                    bencher.iter(|| reference_dd70fe08c5b29acf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_71ED56096DF524DA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_71ed56096df524da(regime);
                    bencher.iter(|| native_71ed56096df524da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_71ED56096DF524DA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_71ed56096df524da(regime);
                    bencher.iter(|| rust_71ed56096df524da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_71ED56096DF524DA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_71ed56096df524da(regime);
                    bencher.iter(|| reference_71ed56096df524da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_06C0225C6B395ECB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_06c0225c6b395ecb(regime);
                    bencher.iter(|| native_06c0225c6b395ecb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_06C0225C6B395ECB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_06c0225c6b395ecb(regime);
                    bencher.iter(|| rust_06c0225c6b395ecb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_06C0225C6B395ECB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_06c0225c6b395ecb(regime);
                    bencher.iter(|| reference_06c0225c6b395ecb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5AB6F5A28E4413A3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5ab6f5a28e4413a3(regime);
                    bencher.iter(|| native_5ab6f5a28e4413a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5AB6F5A28E4413A3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5ab6f5a28e4413a3(regime);
                    bencher.iter(|| rust_5ab6f5a28e4413a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5AB6F5A28E4413A3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5ab6f5a28e4413a3(regime);
                    bencher.iter(|| reference_5ab6f5a28e4413a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_94E4906F3AD184C4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_94e4906f3ad184c4(regime);
                    bencher.iter(|| native_94e4906f3ad184c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_94E4906F3AD184C4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_94e4906f3ad184c4(regime);
                    bencher.iter(|| rust_94e4906f3ad184c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_94E4906F3AD184C4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_94e4906f3ad184c4(regime);
                    bencher.iter(|| reference_94e4906f3ad184c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_836F2B5A9091DEDB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_836f2b5a9091dedb(regime);
                    bencher.iter(|| native_836f2b5a9091dedb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_836F2B5A9091DEDB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_836f2b5a9091dedb(regime);
                    bencher.iter(|| rust_836f2b5a9091dedb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_836F2B5A9091DEDB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_836f2b5a9091dedb(regime);
                    bencher.iter(|| reference_836f2b5a9091dedb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_703CFC03177042BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_703cfc03177042be(regime);
                    bencher.iter(|| native_703cfc03177042be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_703CFC03177042BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_703cfc03177042be(regime);
                    bencher.iter(|| rust_703cfc03177042be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_703CFC03177042BE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_703cfc03177042be(regime);
                    bencher.iter(|| reference_703cfc03177042be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_138D62DE99D7CA60.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_138d62de99d7ca60(regime);
                    bencher.iter(|| native_138d62de99d7ca60(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_138D62DE99D7CA60.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_138d62de99d7ca60(regime);
                    bencher.iter(|| rust_138d62de99d7ca60(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_138D62DE99D7CA60.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_138d62de99d7ca60(regime);
                    bencher.iter(|| reference_138d62de99d7ca60(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_47AF72D20B5C302A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_47af72d20b5c302a(regime);
                    bencher.iter(|| native_47af72d20b5c302a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_47AF72D20B5C302A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_47af72d20b5c302a(regime);
                    bencher.iter(|| rust_47af72d20b5c302a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_47AF72D20B5C302A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_47af72d20b5c302a(regime);
                    bencher.iter(|| reference_47af72d20b5c302a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_06670C553CD5BAF0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_06670c553cd5baf0(regime);
                    bencher.iter(|| native_06670c553cd5baf0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_06670C553CD5BAF0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_06670c553cd5baf0(regime);
                    bencher.iter(|| rust_06670c553cd5baf0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_06670C553CD5BAF0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_06670c553cd5baf0(regime);
                    bencher.iter(|| reference_06670c553cd5baf0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_360320B9F0B3CD21.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_360320b9f0b3cd21(regime);
                    bencher.iter(|| native_360320b9f0b3cd21(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_360320B9F0B3CD21.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_360320b9f0b3cd21(regime);
                    bencher.iter(|| rust_360320b9f0b3cd21(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_360320B9F0B3CD21.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_360320b9f0b3cd21(regime);
                    bencher.iter(|| reference_360320b9f0b3cd21(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B00B009E90B63365.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b00b009e90b63365(regime);
                    bencher.iter(|| native_b00b009e90b63365(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B00B009E90B63365.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b00b009e90b63365(regime);
                    bencher.iter(|| rust_b00b009e90b63365(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B00B009E90B63365.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b00b009e90b63365(regime);
                    bencher.iter(|| reference_b00b009e90b63365(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A8A28535B6171096.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a8a28535b6171096(regime);
                    bencher.iter(|| native_a8a28535b6171096(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A8A28535B6171096.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a8a28535b6171096(regime);
                    bencher.iter(|| rust_a8a28535b6171096(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A8A28535B6171096.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a8a28535b6171096(regime);
                    bencher.iter(|| reference_a8a28535b6171096(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6A3EDA3B2E833B3A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6a3eda3b2e833b3a(regime);
                    bencher.iter(|| native_6a3eda3b2e833b3a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6A3EDA3B2E833B3A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6a3eda3b2e833b3a(regime);
                    bencher.iter(|| rust_6a3eda3b2e833b3a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6A3EDA3B2E833B3A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6a3eda3b2e833b3a(regime);
                    bencher.iter(|| reference_6a3eda3b2e833b3a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4FACD7E911595FD4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4facd7e911595fd4(regime);
                    bencher.iter(|| rust_4facd7e911595fd4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4FACD7E911595FD4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4facd7e911595fd4(regime);
                    bencher.iter(|| reference_4facd7e911595fd4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9D55DAE5C2DFA5B2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9d55dae5c2dfa5b2(regime);
                    bencher.iter(|| native_9d55dae5c2dfa5b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9D55DAE5C2DFA5B2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9d55dae5c2dfa5b2(regime);
                    bencher.iter(|| rust_9d55dae5c2dfa5b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9D55DAE5C2DFA5B2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9d55dae5c2dfa5b2(regime);
                    bencher.iter(|| reference_9d55dae5c2dfa5b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AA4E38CEBE31E07C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_aa4e38cebe31e07c(regime);
                    bencher.iter(|| native_aa4e38cebe31e07c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AA4E38CEBE31E07C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aa4e38cebe31e07c(regime);
                    bencher.iter(|| rust_aa4e38cebe31e07c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AA4E38CEBE31E07C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aa4e38cebe31e07c(regime);
                    bencher.iter(|| reference_aa4e38cebe31e07c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C8CF1C1B06429D26.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c8cf1c1b06429d26(regime);
                    bencher.iter(|| native_c8cf1c1b06429d26(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C8CF1C1B06429D26.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c8cf1c1b06429d26(regime);
                    bencher.iter(|| rust_c8cf1c1b06429d26(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C8CF1C1B06429D26.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c8cf1c1b06429d26(regime);
                    bencher.iter(|| reference_c8cf1c1b06429d26(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_2F6EA7800EA052BA , RUST_2F6EA7800EA052BA , REFERENCE_2F6EA7800EA052BA , NATIVE_9683FDD73A047A74 , RUST_9683FDD73A047A74 , REFERENCE_9683FDD73A047A74 , NATIVE_1CCD3DDD6CFE4633 , RUST_1CCD3DDD6CFE4633 , REFERENCE_1CCD3DDD6CFE4633 , NATIVE_0D7F613277CA265A , RUST_0D7F613277CA265A , REFERENCE_0D7F613277CA265A , NATIVE_EE1B33ABEE7C2CB5 , RUST_EE1B33ABEE7C2CB5 , REFERENCE_EE1B33ABEE7C2CB5 , NATIVE_D1E9C51043979BA6 , RUST_D1E9C51043979BA6 , REFERENCE_D1E9C51043979BA6 , NATIVE_AA773427F52EF2FE , RUST_AA773427F52EF2FE , REFERENCE_AA773427F52EF2FE , NATIVE_F8CC9347BFFBB444 , RUST_F8CC9347BFFBB444 , REFERENCE_F8CC9347BFFBB444 , NATIVE_D42A1D53A84E57DF , RUST_D42A1D53A84E57DF , REFERENCE_D42A1D53A84E57DF , NATIVE_F459C24D7994BE3F , RUST_F459C24D7994BE3F , REFERENCE_F459C24D7994BE3F , NATIVE_46C7378B2D32034C , RUST_46C7378B2D32034C , REFERENCE_46C7378B2D32034C , NATIVE_3D22F0C73BDE295E , RUST_3D22F0C73BDE295E , REFERENCE_3D22F0C73BDE295E , NATIVE_F4ED40A27E47A025 , RUST_F4ED40A27E47A025 , REFERENCE_F4ED40A27E47A025 , NATIVE_D8EB5333084B8A37 , RUST_D8EB5333084B8A37 , REFERENCE_D8EB5333084B8A37 , NATIVE_DD70FE08C5B29ACF , RUST_DD70FE08C5B29ACF , REFERENCE_DD70FE08C5B29ACF , NATIVE_71ED56096DF524DA , RUST_71ED56096DF524DA , REFERENCE_71ED56096DF524DA , NATIVE_06C0225C6B395ECB , RUST_06C0225C6B395ECB , REFERENCE_06C0225C6B395ECB , NATIVE_5AB6F5A28E4413A3 , RUST_5AB6F5A28E4413A3 , REFERENCE_5AB6F5A28E4413A3 , NATIVE_94E4906F3AD184C4 , RUST_94E4906F3AD184C4 , REFERENCE_94E4906F3AD184C4 , NATIVE_836F2B5A9091DEDB , RUST_836F2B5A9091DEDB , REFERENCE_836F2B5A9091DEDB , NATIVE_703CFC03177042BE , RUST_703CFC03177042BE , REFERENCE_703CFC03177042BE , NATIVE_138D62DE99D7CA60 , RUST_138D62DE99D7CA60 , REFERENCE_138D62DE99D7CA60 , NATIVE_47AF72D20B5C302A , RUST_47AF72D20B5C302A , REFERENCE_47AF72D20B5C302A , NATIVE_06670C553CD5BAF0 , RUST_06670C553CD5BAF0 , REFERENCE_06670C553CD5BAF0 , NATIVE_360320B9F0B3CD21 , RUST_360320B9F0B3CD21 , REFERENCE_360320B9F0B3CD21 , NATIVE_B00B009E90B63365 , RUST_B00B009E90B63365 , REFERENCE_B00B009E90B63365 , NATIVE_A8A28535B6171096 , RUST_A8A28535B6171096 , REFERENCE_A8A28535B6171096 , NATIVE_6A3EDA3B2E833B3A , RUST_6A3EDA3B2E833B3A , REFERENCE_6A3EDA3B2E833B3A , RUST_4FACD7E911595FD4 , REFERENCE_4FACD7E911595FD4 , NATIVE_9D55DAE5C2DFA5B2 , RUST_9D55DAE5C2DFA5B2 , REFERENCE_9D55DAE5C2DFA5B2 , NATIVE_AA4E38CEBE31E07C , RUST_AA4E38CEBE31E07C , REFERENCE_AA4E38CEBE31E07C , NATIVE_C8CF1C1B06429D26 , RUST_C8CF1C1B06429D26 , REFERENCE_C8CF1C1B06429D26] , } , } ,);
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
