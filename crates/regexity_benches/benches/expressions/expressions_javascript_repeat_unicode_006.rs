//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_repeat_unicode_006";
regexity::regex!(
    Native0,
    "boundary=([-_\\w\\d]{10,70})",
    dialect = JavaScript
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "boundary=([-_\\w\\d]{10,70})", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "__VITE_PUBLIC_ASSET__([a-z\\d]{8})__",
    dialect = JavaScript
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "__VITE_PUBLIC_ASSET__([a-z\\d]{8})__",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "--(.*?)\\s--(.*?)", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "--(.*?)\\s--(.*?)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "export default (.*?)Directive",
    dialect = JavaScript
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "export default (.*?)Directive", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "Failed to load url (.*?) \\(resolved id:",
    dialect = JavaScript
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "Failed to load url (.*?) \\(resolved id:",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "<example>([\\s\\S]*?)<\\/example>",
    dialect = JavaScript
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "<example>([\\s\\S]*?)<\\/example>", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "\"(.*?)\" from the root project",
    dialect = JavaScript
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "\"(.*?)\" from the root project", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "__VUE_EXP_START__(.*?)__VUE_EXP_END__",
    dialect = JavaScript
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "__VUE_EXP_START__(.*?)__VUE_EXP_END__",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "\\`(.*?)\\`", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "\\`(.*?)\\`", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "declare namespace postcssrc \\{([\\s\\S]*?)\\n\\}\\s*\\nexport = postcssrc",
    dialect = JavaScript
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "declare namespace postcssrc \\{([\\s\\S]*?)\\n\\}\\s*\\nexport = postcssrc",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "AssertionError(.*)", dialect = JavaScript);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "AssertionError(.*)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "hmr update (.*)", dialect = JavaScript);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "hmr update (.*)", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "charset=(.*)", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "charset=(.*)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "\\/Volumes\\/(.*)", dialect = JavaScript);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "\\/Volumes\\/(.*)", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "page reload (.*)", dialect = JavaScript);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "page reload (.*)", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "DevTools listening on (.*)", dialect = JavaScript);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "DevTools listening on (.*)", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "--([^=]*)=?(.*)", dialect = JavaScript);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "--([^=]*)=?(.*)", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "\\((\\S*)(?::(\\d+))(?::(\\d+))\\)",
    dialect = JavaScript
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "\\((\\S*)(?::(\\d+))(?::(\\d+))\\)", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "\\[([^\\]]*)\\]\\((.*?)\\)", dialect = JavaScript);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "\\[([^\\]]*)\\]\\((.*?)\\)", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "\\*\\*langs: (.*)\\*\\*(.*)",
    dialect = JavaScript
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "\\*\\*langs: (.*)\\*\\*(.*)", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "The requested module '(.*)' does not provide an export named '(.*)'",
    dialect = JavaScript
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "The requested module '(.*)' does not provide an export named '(.*)'",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "\\[([^\\]]*)\\]\\{1,2\\}", dialect = JavaScript);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "\\[([^\\]]*)\\]\\{1,2\\}", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "`([^`]*)`", dialect = JavaScript);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "`([^`]*)`", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "\\((.*)\\)", dialect = JavaScript);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "\\((.*)\\)", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "\\[(.*)\\]", dialect = JavaScript);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "\\[(.*)\\]", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "class=\"([^\"]*)\"", dialect = JavaScript);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "class=\"([^\"]*)\"", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "Undefined tag: '(.*)'", dialect = JavaScript);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "Undefined tag: '(.*)'", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "import\\([\"']([^\"']+)[\"']\\)",
    dialect = JavaScript
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "import\\([\"']([^\"']+)[\"']\\)", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "require\\(['\"`](.+)['\"`]\\)",
    dialect = JavaScript
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "require\\(['\"`](.+)['\"`]\\)", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "defineProps\\([\\s\\S]+?\\)",
    dialect = JavaScript
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "defineProps\\([\\s\\S]+?\\)", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, " position\\s+(\\d+)", dialect = JavaScript);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, " position\\s+(\\d+)", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "node@runtime:[\\d.]+", dialect = JavaScript);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "node@runtime:[\\d.]+", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 13119usize,
        id: "8cc61a39c57a36f4",
        pattern: "boundary=([-_\\w\\d]{10,70})",
        engine: "ECMAScript RegExp",
        url: "https://github.com/axios/axios/blob/84a9f3b9a4f3244b8c8e818f557d64c7b964fb25/lib/adapters/http.js",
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
        index: 13006usize,
        id: "029078c1a6e02fbb",
        pattern: "__VITE_PUBLIC_ASSET__([a-z\\d]{8})__",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/asset.ts",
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
        index: 3323usize,
        id: "0d816100b0dd6c7e",
        pattern: "--(.*?)\\s--(.*?)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/tailwindcss/src/utilities.ts",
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
        index: 13257usize,
        id: "0dbc881193545247",
        pattern: "export default (.*?)Directive",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/scripts/cmd/prebuild.js",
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
        index: 4837usize,
        id: "1a204f631a771c7f",
        pattern: "Failed to load url (.*?) \\(resolved id:",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/core/errors/dev/vite.ts",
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
        index: 4391usize,
        id: "76189c20a989d512",
        pattern: "<example>([\\s\\S]*?)<\\/example>",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright/src/agents/agentParser.ts",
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
        index: 264usize,
        id: "7f9bc445db769427",
        pattern: "\"(.*?)\" from the root project",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-upgrade/src/utils/version.ts",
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
        index: 13007usize,
        id: "be962fff54aeec2a",
        pattern: "__VUE_EXP_START__(.*?)__VUE_EXP_END__",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/packages/compiler-dom/src/transforms/stringifyStatic.ts",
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
        index: 7564usize,
        id: "bed357650878bd1f",
        pattern: "\\`(.*?)\\`",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/manual/resources/lesson.js",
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
        index: 13195usize,
        id: "36a6a4a989512b32",
        pattern: "declare namespace postcssrc \\{([\\s\\S]*?)\\n\\}\\s*\\nexport = postcssrc",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/rolldown.dts.config.ts",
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
        index: 4641usize,
        id: "048c3b7d6a6d2208",
        pattern: "AssertionError(.*)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/jest-circus/src/formatNodeAssertErrors.ts",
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
        index: 13355usize,
        id: "1549b868f1a28c10",
        pattern: "hmr update (.*)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/core/logger/vite.ts",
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
        index: 13141usize,
        id: "896529483318bba5",
        pattern: "charset=(.*)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright/src/reporters/html.ts",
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
        index: 6841usize,
        id: "b15009e32f3539dd",
        pattern: "\\/Volumes\\/(.*)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/puppeteer/puppeteer/blob/18d58ff50af8075115c1c15916c97c16fac45796/packages/browsers/src/fileUtil.ts",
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
        index: 13624usize,
        id: "b1b4d932ba5369de",
        pattern: "page reload (.*)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/core/logger/vite.ts",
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
        index: 4803usize,
        id: "fe66bad6f69fb9c6",
        pattern: "DevTools listening on (.*)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright-core/src/server/chromium/chromium.ts",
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
        index: 3324usize,
        id: "06915beb5e30f0c0",
        pattern: "--([^=]*)=?(.*)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright-core/src/server/electron/loader.ts",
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
        index: 6394usize,
        id: "87fe49091c983908",
        pattern: "\\((\\S*)(?::(\\d+))(?::(\\d+))\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-core/sources/nodeUtils.ts",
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
        index: 7350usize,
        id: "4094d6149b312b96",
        pattern: "\\[([^\\]]*)\\]\\((.*?)\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/utils/doclint/dotnetXmlDocumentation.js",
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
        index: 6566usize,
        id: "9251203cc940074c",
        pattern: "\\*\\*langs: (.*)\\*\\*(.*)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/utils/markdown.js",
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
        index: 5195usize,
        id: "6d5cb63828c04345",
        pattern: "The requested module '(.*)' does not provide an export named '(.*)'",
        engine: "ECMAScript RegExp",
        url: "https://github.com/parcel-bundler/parcel/blob/59484858a1a0bcbb71f74088956bb437a2db6505/packages/dev/esm-fuzzer/index.js",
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
        index: 7353usize,
        id: "51fadb6629fc1ef8",
        pattern: "\\[([^\\]]*)\\]\\{1,2\\}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/tooling/generate-css-data.js",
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
        index: 13031usize,
        id: "a57787e6d727ebaa",
        pattern: "`([^`]*)`",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/utils/doclint/dotnetXmlDocumentation.js",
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
        index: 6370usize,
        id: "a9d0e5c1c8400ec1",
        pattern: "\\((.*)\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/scripts/release.js",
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
        index: 7321usize,
        id: "ba92939fd5b2d110",
        pattern: "\\[(.*)\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/utils/check_deps.js",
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
        index: 13148usize,
        id: "e2daa0e8d94f4549",
        pattern: "class=\"([^\"]*)\"",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/tooling/compare-html-minifiers.js",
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
        index: 5215usize,
        id: "e6b95072fcdab55a",
        pattern: "Undefined tag: '(.*)'",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/integrations/markdoc/src/content-entry-type.ts",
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
        index: 13468usize,
        id: "cf4a5eb3b296e3a2",
        pattern: "import\\([\"']([^\"']+)[\"']\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/TypeScript/blob/5739027c9a7df24e27123f453a50c011b37717b6/Herebyfile.mjs",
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
        index: 13704usize,
        id: "fce7f249cca5570f",
        pattern: "require\\(['\"`](.+)['\"`]\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-node/src/get-module-dependencies.ts",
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
        index: 13201usize,
        id: "8791680f219d6bf1",
        pattern: "defineProps\\([\\s\\S]+?\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/integrations/vue/src/editor.cts",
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
        index: 242usize,
        id: "99334cf4426aa856",
        pattern: " position\\s+(\\d+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/errors/JSONParseError.js",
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
        index: 13585usize,
        id: "002181a4e837d1e4",
        pattern: "node@runtime:[\\d.]+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/.meta-updater/src/index.ts",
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
    fn setup_native_8cc61a39c57a36f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8CC61A39C57A36F4,
        GROUP_NAME,
        "count_javascript_boundary_w_d_10_8cc61a39c57a36f4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8cc61a39c57a36f4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8cc61a39c57a36f4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8cc61a39c57a36f4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8cc61a39c57a36f4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8cc61a39c57a36f4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8cc61a39c57a36f4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8cc61a39c57a36f4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8cc61a39c57a36f4)]
    #[bench::space_run(args = (8usize), setup = setup_native_8cc61a39c57a36f4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8cc61a39c57a36f4)]
    #[bench::alternating(args = (10usize), setup = setup_native_8cc61a39c57a36f4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8cc61a39c57a36f4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8cc61a39c57a36f4)]
    fn native_8cc61a39c57a36f4(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8cc61a39c57a36f4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8cc61a39c57a36f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8CC61A39C57A36F4,
        GROUP_NAME,
        "count_rust_boundary_w_d_10_8cc61a39c57a36f4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8cc61a39c57a36f4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8cc61a39c57a36f4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8cc61a39c57a36f4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8cc61a39c57a36f4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8cc61a39c57a36f4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8cc61a39c57a36f4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8cc61a39c57a36f4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8cc61a39c57a36f4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8cc61a39c57a36f4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8cc61a39c57a36f4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8cc61a39c57a36f4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8cc61a39c57a36f4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8cc61a39c57a36f4)]
    fn rust_8cc61a39c57a36f4(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8cc61a39c57a36f4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8cc61a39c57a36f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8CC61A39C57A36F4,
        GROUP_NAME,
        "count_rust_boundary_w_d_10_8cc61a39c57a36f4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8cc61a39c57a36f4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8cc61a39c57a36f4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8cc61a39c57a36f4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8cc61a39c57a36f4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8cc61a39c57a36f4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8cc61a39c57a36f4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8cc61a39c57a36f4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8cc61a39c57a36f4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8cc61a39c57a36f4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8cc61a39c57a36f4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8cc61a39c57a36f4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8cc61a39c57a36f4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8cc61a39c57a36f4)]
    fn reference_8cc61a39c57a36f4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8cc61a39c57a36f4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_029078c1a6e02fbb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_029078C1A6E02FBB,
        GROUP_NAME,
        "count_javascript_vite_public_asset_a_029078c1a6e02fbb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_029078c1a6e02fbb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_029078c1a6e02fbb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_029078c1a6e02fbb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_029078c1a6e02fbb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_029078c1a6e02fbb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_029078c1a6e02fbb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_029078c1a6e02fbb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_029078c1a6e02fbb)]
    #[bench::space_run(args = (8usize), setup = setup_native_029078c1a6e02fbb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_029078c1a6e02fbb)]
    #[bench::alternating(args = (10usize), setup = setup_native_029078c1a6e02fbb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_029078c1a6e02fbb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_029078c1a6e02fbb)]
    fn native_029078c1a6e02fbb(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_029078c1a6e02fbb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_029078c1a6e02fbb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_029078C1A6E02FBB,
        GROUP_NAME,
        "count_rust_vite_public_asset_a_029078c1a6e02fbb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_029078c1a6e02fbb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_029078c1a6e02fbb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_029078c1a6e02fbb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_029078c1a6e02fbb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_029078c1a6e02fbb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_029078c1a6e02fbb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_029078c1a6e02fbb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_029078c1a6e02fbb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_029078c1a6e02fbb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_029078c1a6e02fbb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_029078c1a6e02fbb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_029078c1a6e02fbb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_029078c1a6e02fbb)]
    fn rust_029078c1a6e02fbb(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_029078c1a6e02fbb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_029078c1a6e02fbb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_029078C1A6E02FBB,
        GROUP_NAME,
        "count_rust_vite_public_asset_a_029078c1a6e02fbb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_029078c1a6e02fbb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_029078c1a6e02fbb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_029078c1a6e02fbb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_029078c1a6e02fbb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_029078c1a6e02fbb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_029078c1a6e02fbb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_029078c1a6e02fbb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_029078c1a6e02fbb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_029078c1a6e02fbb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_029078c1a6e02fbb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_029078c1a6e02fbb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_029078c1a6e02fbb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_029078c1a6e02fbb)]
    fn reference_029078c1a6e02fbb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_029078c1a6e02fbb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0d816100b0dd6c7e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0D816100B0DD6C7E,
        GROUP_NAME,
        "count_javascript_s_0d816100b0dd6c7e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0d816100b0dd6c7e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0d816100b0dd6c7e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0d816100b0dd6c7e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0d816100b0dd6c7e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0d816100b0dd6c7e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0d816100b0dd6c7e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0d816100b0dd6c7e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0d816100b0dd6c7e)]
    #[bench::space_run(args = (8usize), setup = setup_native_0d816100b0dd6c7e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0d816100b0dd6c7e)]
    #[bench::alternating(args = (10usize), setup = setup_native_0d816100b0dd6c7e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0d816100b0dd6c7e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0d816100b0dd6c7e)]
    fn native_0d816100b0dd6c7e(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0d816100b0dd6c7e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0d816100b0dd6c7e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0D816100B0DD6C7E, GROUP_NAME, "count_rust_s_0d816100b0dd6c7e")]
    #[bench::empty(args = (0usize), setup = setup_rust_0d816100b0dd6c7e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0d816100b0dd6c7e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0d816100b0dd6c7e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0d816100b0dd6c7e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0d816100b0dd6c7e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0d816100b0dd6c7e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0d816100b0dd6c7e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0d816100b0dd6c7e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0d816100b0dd6c7e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0d816100b0dd6c7e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0d816100b0dd6c7e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0d816100b0dd6c7e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0d816100b0dd6c7e)]
    fn rust_0d816100b0dd6c7e(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0d816100b0dd6c7e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0d816100b0dd6c7e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0D816100B0DD6C7E,
        GROUP_NAME,
        "count_rust_s_0d816100b0dd6c7e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0d816100b0dd6c7e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0d816100b0dd6c7e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0d816100b0dd6c7e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0d816100b0dd6c7e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0d816100b0dd6c7e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0d816100b0dd6c7e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0d816100b0dd6c7e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0d816100b0dd6c7e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0d816100b0dd6c7e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0d816100b0dd6c7e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0d816100b0dd6c7e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0d816100b0dd6c7e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0d816100b0dd6c7e)]
    fn reference_0d816100b0dd6c7e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0d816100b0dd6c7e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0dbc881193545247(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0DBC881193545247,
        GROUP_NAME,
        "count_javascript_export_default_directive_0dbc881193545247"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0dbc881193545247)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0dbc881193545247)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0dbc881193545247)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0dbc881193545247)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0dbc881193545247)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0dbc881193545247)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0dbc881193545247)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0dbc881193545247)]
    #[bench::space_run(args = (8usize), setup = setup_native_0dbc881193545247)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0dbc881193545247)]
    #[bench::alternating(args = (10usize), setup = setup_native_0dbc881193545247)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0dbc881193545247)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0dbc881193545247)]
    fn native_0dbc881193545247(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0dbc881193545247"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0dbc881193545247(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0DBC881193545247,
        GROUP_NAME,
        "count_rust_export_default_directive_0dbc881193545247"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0dbc881193545247)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0dbc881193545247)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0dbc881193545247)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0dbc881193545247)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0dbc881193545247)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0dbc881193545247)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0dbc881193545247)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0dbc881193545247)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0dbc881193545247)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0dbc881193545247)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0dbc881193545247)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0dbc881193545247)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0dbc881193545247)]
    fn rust_0dbc881193545247(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0dbc881193545247"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0dbc881193545247(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0DBC881193545247,
        GROUP_NAME,
        "count_rust_export_default_directive_0dbc881193545247"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0dbc881193545247)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0dbc881193545247)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0dbc881193545247)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0dbc881193545247)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0dbc881193545247)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0dbc881193545247)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0dbc881193545247)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0dbc881193545247)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0dbc881193545247)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0dbc881193545247)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0dbc881193545247)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0dbc881193545247)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0dbc881193545247)]
    fn reference_0dbc881193545247(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0dbc881193545247"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1a204f631a771c7f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1A204F631A771C7F,
        GROUP_NAME,
        "count_javascript_failed_to_load_url_1a204f631a771c7f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1a204f631a771c7f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1a204f631a771c7f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1a204f631a771c7f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1a204f631a771c7f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1a204f631a771c7f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1a204f631a771c7f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1a204f631a771c7f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1a204f631a771c7f)]
    #[bench::space_run(args = (8usize), setup = setup_native_1a204f631a771c7f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1a204f631a771c7f)]
    #[bench::alternating(args = (10usize), setup = setup_native_1a204f631a771c7f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1a204f631a771c7f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1a204f631a771c7f)]
    fn native_1a204f631a771c7f(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1a204f631a771c7f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1a204f631a771c7f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1A204F631A771C7F,
        GROUP_NAME,
        "count_rust_failed_to_load_url_1a204f631a771c7f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1a204f631a771c7f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1a204f631a771c7f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1a204f631a771c7f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1a204f631a771c7f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1a204f631a771c7f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1a204f631a771c7f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1a204f631a771c7f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1a204f631a771c7f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1a204f631a771c7f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1a204f631a771c7f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1a204f631a771c7f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1a204f631a771c7f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1a204f631a771c7f)]
    fn rust_1a204f631a771c7f(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1a204f631a771c7f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1a204f631a771c7f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1A204F631A771C7F,
        GROUP_NAME,
        "count_rust_failed_to_load_url_1a204f631a771c7f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1a204f631a771c7f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1a204f631a771c7f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1a204f631a771c7f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1a204f631a771c7f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1a204f631a771c7f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1a204f631a771c7f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1a204f631a771c7f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1a204f631a771c7f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1a204f631a771c7f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1a204f631a771c7f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1a204f631a771c7f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1a204f631a771c7f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1a204f631a771c7f)]
    fn reference_1a204f631a771c7f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1a204f631a771c7f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_76189c20a989d512(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_76189C20A989D512,
        GROUP_NAME,
        "count_rust_example_s_s_example_76189c20a989d512"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_76189c20a989d512)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_76189c20a989d512)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_76189c20a989d512)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_76189c20a989d512)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_76189c20a989d512)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_76189c20a989d512)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_76189c20a989d512)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_76189c20a989d512)]
    #[bench::space_run(args = (8usize), setup = setup_rust_76189c20a989d512)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_76189c20a989d512)]
    #[bench::alternating(args = (10usize), setup = setup_rust_76189c20a989d512)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_76189c20a989d512)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_76189c20a989d512)]
    fn rust_76189c20a989d512(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_76189c20a989d512"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_76189c20a989d512(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_76189C20A989D512,
        GROUP_NAME,
        "count_rust_example_s_s_example_76189c20a989d512"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_76189c20a989d512)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_76189c20a989d512)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_76189c20a989d512)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_76189c20a989d512)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_76189c20a989d512)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_76189c20a989d512)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_76189c20a989d512)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_76189c20a989d512)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_76189c20a989d512)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_76189c20a989d512)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_76189c20a989d512)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_76189c20a989d512)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_76189c20a989d512)]
    fn reference_76189c20a989d512(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_76189c20a989d512"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7f9bc445db769427(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7F9BC445DB769427,
        GROUP_NAME,
        "count_javascript_from_the_root_project_7f9bc445db769427"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7f9bc445db769427)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7f9bc445db769427)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7f9bc445db769427)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7f9bc445db769427)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7f9bc445db769427)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7f9bc445db769427)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7f9bc445db769427)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7f9bc445db769427)]
    #[bench::space_run(args = (8usize), setup = setup_native_7f9bc445db769427)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7f9bc445db769427)]
    #[bench::alternating(args = (10usize), setup = setup_native_7f9bc445db769427)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7f9bc445db769427)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7f9bc445db769427)]
    fn native_7f9bc445db769427(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7f9bc445db769427"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7f9bc445db769427(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7F9BC445DB769427,
        GROUP_NAME,
        "count_rust_from_the_root_project_7f9bc445db769427"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7f9bc445db769427)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7f9bc445db769427)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7f9bc445db769427)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7f9bc445db769427)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7f9bc445db769427)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7f9bc445db769427)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7f9bc445db769427)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7f9bc445db769427)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7f9bc445db769427)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7f9bc445db769427)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7f9bc445db769427)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7f9bc445db769427)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7f9bc445db769427)]
    fn rust_7f9bc445db769427(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7f9bc445db769427"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7f9bc445db769427(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7F9BC445DB769427,
        GROUP_NAME,
        "count_rust_from_the_root_project_7f9bc445db769427"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7f9bc445db769427)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7f9bc445db769427)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7f9bc445db769427)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7f9bc445db769427)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7f9bc445db769427)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7f9bc445db769427)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7f9bc445db769427)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7f9bc445db769427)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7f9bc445db769427)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7f9bc445db769427)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7f9bc445db769427)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7f9bc445db769427)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7f9bc445db769427)]
    fn reference_7f9bc445db769427(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7f9bc445db769427"
        );
        std::hint::black_box(result)
    }
    fn setup_native_be962fff54aeec2a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BE962FFF54AEEC2A,
        GROUP_NAME,
        "count_javascript_vue_exp_start_vue_be962fff54aeec2a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_be962fff54aeec2a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_be962fff54aeec2a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_be962fff54aeec2a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_be962fff54aeec2a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_be962fff54aeec2a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_be962fff54aeec2a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_be962fff54aeec2a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_be962fff54aeec2a)]
    #[bench::space_run(args = (8usize), setup = setup_native_be962fff54aeec2a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_be962fff54aeec2a)]
    #[bench::alternating(args = (10usize), setup = setup_native_be962fff54aeec2a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_be962fff54aeec2a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_be962fff54aeec2a)]
    fn native_be962fff54aeec2a(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_be962fff54aeec2a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_be962fff54aeec2a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BE962FFF54AEEC2A,
        GROUP_NAME,
        "count_rust_vue_exp_start_vue_be962fff54aeec2a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_be962fff54aeec2a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_be962fff54aeec2a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_be962fff54aeec2a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_be962fff54aeec2a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_be962fff54aeec2a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_be962fff54aeec2a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_be962fff54aeec2a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_be962fff54aeec2a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_be962fff54aeec2a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_be962fff54aeec2a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_be962fff54aeec2a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_be962fff54aeec2a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_be962fff54aeec2a)]
    fn rust_be962fff54aeec2a(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_be962fff54aeec2a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_be962fff54aeec2a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BE962FFF54AEEC2A,
        GROUP_NAME,
        "count_rust_vue_exp_start_vue_be962fff54aeec2a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_be962fff54aeec2a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_be962fff54aeec2a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_be962fff54aeec2a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_be962fff54aeec2a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_be962fff54aeec2a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_be962fff54aeec2a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_be962fff54aeec2a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_be962fff54aeec2a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_be962fff54aeec2a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_be962fff54aeec2a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_be962fff54aeec2a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_be962fff54aeec2a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_be962fff54aeec2a)]
    fn reference_be962fff54aeec2a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_be962fff54aeec2a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bed357650878bd1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BED357650878BD1F,
        GROUP_NAME,
        "count_javascript_pattern_bed357650878bd1f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bed357650878bd1f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bed357650878bd1f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bed357650878bd1f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bed357650878bd1f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bed357650878bd1f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bed357650878bd1f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bed357650878bd1f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bed357650878bd1f)]
    #[bench::space_run(args = (8usize), setup = setup_native_bed357650878bd1f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bed357650878bd1f)]
    #[bench::alternating(args = (10usize), setup = setup_native_bed357650878bd1f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bed357650878bd1f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bed357650878bd1f)]
    fn native_bed357650878bd1f(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bed357650878bd1f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bed357650878bd1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BED357650878BD1F,
        GROUP_NAME,
        "count_rust_pattern_bed357650878bd1f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bed357650878bd1f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bed357650878bd1f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bed357650878bd1f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bed357650878bd1f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bed357650878bd1f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bed357650878bd1f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bed357650878bd1f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bed357650878bd1f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bed357650878bd1f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bed357650878bd1f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bed357650878bd1f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bed357650878bd1f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bed357650878bd1f)]
    fn rust_bed357650878bd1f(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bed357650878bd1f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bed357650878bd1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BED357650878BD1F,
        GROUP_NAME,
        "count_rust_pattern_bed357650878bd1f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bed357650878bd1f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bed357650878bd1f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bed357650878bd1f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bed357650878bd1f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bed357650878bd1f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bed357650878bd1f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bed357650878bd1f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bed357650878bd1f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bed357650878bd1f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bed357650878bd1f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bed357650878bd1f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bed357650878bd1f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bed357650878bd1f)]
    fn reference_bed357650878bd1f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bed357650878bd1f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_36a6a4a989512b32(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_36A6A4A989512B32,
        GROUP_NAME,
        "count_javascript_declare_namespace_postcssrc_36a6a4a989512b32"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_36a6a4a989512b32)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_36a6a4a989512b32)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_36a6a4a989512b32)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_36a6a4a989512b32)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_36a6a4a989512b32)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_36a6a4a989512b32)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_36a6a4a989512b32)]
    #[bench::zero_run(args = (7usize), setup = setup_native_36a6a4a989512b32)]
    #[bench::space_run(args = (8usize), setup = setup_native_36a6a4a989512b32)]
    #[bench::newline_run(args = (9usize), setup = setup_native_36a6a4a989512b32)]
    #[bench::alternating(args = (10usize), setup = setup_native_36a6a4a989512b32)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_36a6a4a989512b32)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_36a6a4a989512b32)]
    fn native_36a6a4a989512b32(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_36a6a4a989512b32"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_36a6a4a989512b32(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_36A6A4A989512B32,
        GROUP_NAME,
        "count_rust_declare_namespace_postcssrc_36a6a4a989512b32"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_36a6a4a989512b32)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_36a6a4a989512b32)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_36a6a4a989512b32)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_36a6a4a989512b32)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_36a6a4a989512b32)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_36a6a4a989512b32)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_36a6a4a989512b32)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_36a6a4a989512b32)]
    #[bench::space_run(args = (8usize), setup = setup_rust_36a6a4a989512b32)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_36a6a4a989512b32)]
    #[bench::alternating(args = (10usize), setup = setup_rust_36a6a4a989512b32)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_36a6a4a989512b32)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_36a6a4a989512b32)]
    fn rust_36a6a4a989512b32(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_36a6a4a989512b32"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_36a6a4a989512b32(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_36A6A4A989512B32,
        GROUP_NAME,
        "count_rust_declare_namespace_postcssrc_36a6a4a989512b32"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_36a6a4a989512b32)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_36a6a4a989512b32)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_36a6a4a989512b32)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_36a6a4a989512b32)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_36a6a4a989512b32)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_36a6a4a989512b32)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_36a6a4a989512b32)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_36a6a4a989512b32)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_36a6a4a989512b32)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_36a6a4a989512b32)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_36a6a4a989512b32)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_36a6a4a989512b32)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_36a6a4a989512b32)]
    fn reference_36a6a4a989512b32(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_36a6a4a989512b32"
        );
        std::hint::black_box(result)
    }
    fn setup_native_048c3b7d6a6d2208(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_048C3B7D6A6D2208,
        GROUP_NAME,
        "count_javascript_assertionerror_048c3b7d6a6d2208"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_048c3b7d6a6d2208)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_048c3b7d6a6d2208)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_048c3b7d6a6d2208)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_048c3b7d6a6d2208)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_048c3b7d6a6d2208)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_048c3b7d6a6d2208)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_048c3b7d6a6d2208)]
    #[bench::zero_run(args = (7usize), setup = setup_native_048c3b7d6a6d2208)]
    #[bench::space_run(args = (8usize), setup = setup_native_048c3b7d6a6d2208)]
    #[bench::newline_run(args = (9usize), setup = setup_native_048c3b7d6a6d2208)]
    #[bench::alternating(args = (10usize), setup = setup_native_048c3b7d6a6d2208)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_048c3b7d6a6d2208)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_048c3b7d6a6d2208)]
    fn native_048c3b7d6a6d2208(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_048c3b7d6a6d2208"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_048c3b7d6a6d2208(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_048C3B7D6A6D2208,
        GROUP_NAME,
        "count_rust_assertionerror_048c3b7d6a6d2208"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_048c3b7d6a6d2208)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_048c3b7d6a6d2208)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_048c3b7d6a6d2208)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_048c3b7d6a6d2208)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_048c3b7d6a6d2208)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_048c3b7d6a6d2208)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_048c3b7d6a6d2208)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_048c3b7d6a6d2208)]
    #[bench::space_run(args = (8usize), setup = setup_rust_048c3b7d6a6d2208)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_048c3b7d6a6d2208)]
    #[bench::alternating(args = (10usize), setup = setup_rust_048c3b7d6a6d2208)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_048c3b7d6a6d2208)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_048c3b7d6a6d2208)]
    fn rust_048c3b7d6a6d2208(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_048c3b7d6a6d2208"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_048c3b7d6a6d2208(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_048C3B7D6A6D2208,
        GROUP_NAME,
        "count_rust_assertionerror_048c3b7d6a6d2208"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_048c3b7d6a6d2208)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_048c3b7d6a6d2208)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_048c3b7d6a6d2208)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_048c3b7d6a6d2208)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_048c3b7d6a6d2208)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_048c3b7d6a6d2208)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_048c3b7d6a6d2208)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_048c3b7d6a6d2208)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_048c3b7d6a6d2208)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_048c3b7d6a6d2208)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_048c3b7d6a6d2208)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_048c3b7d6a6d2208)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_048c3b7d6a6d2208)]
    fn reference_048c3b7d6a6d2208(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_048c3b7d6a6d2208"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1549b868f1a28c10(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1549B868F1A28C10,
        GROUP_NAME,
        "count_javascript_hmr_update_1549b868f1a28c10"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1549b868f1a28c10)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1549b868f1a28c10)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1549b868f1a28c10)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1549b868f1a28c10)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1549b868f1a28c10)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1549b868f1a28c10)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1549b868f1a28c10)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1549b868f1a28c10)]
    #[bench::space_run(args = (8usize), setup = setup_native_1549b868f1a28c10)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1549b868f1a28c10)]
    #[bench::alternating(args = (10usize), setup = setup_native_1549b868f1a28c10)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1549b868f1a28c10)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1549b868f1a28c10)]
    fn native_1549b868f1a28c10(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1549b868f1a28c10"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1549b868f1a28c10(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1549B868F1A28C10,
        GROUP_NAME,
        "count_rust_hmr_update_1549b868f1a28c10"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1549b868f1a28c10)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1549b868f1a28c10)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1549b868f1a28c10)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1549b868f1a28c10)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1549b868f1a28c10)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1549b868f1a28c10)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1549b868f1a28c10)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1549b868f1a28c10)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1549b868f1a28c10)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1549b868f1a28c10)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1549b868f1a28c10)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1549b868f1a28c10)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1549b868f1a28c10)]
    fn rust_1549b868f1a28c10(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1549b868f1a28c10"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1549b868f1a28c10(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1549B868F1A28C10,
        GROUP_NAME,
        "count_rust_hmr_update_1549b868f1a28c10"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1549b868f1a28c10)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1549b868f1a28c10)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1549b868f1a28c10)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1549b868f1a28c10)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1549b868f1a28c10)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1549b868f1a28c10)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1549b868f1a28c10)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1549b868f1a28c10)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1549b868f1a28c10)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1549b868f1a28c10)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1549b868f1a28c10)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1549b868f1a28c10)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1549b868f1a28c10)]
    fn reference_1549b868f1a28c10(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1549b868f1a28c10"
        );
        std::hint::black_box(result)
    }
    fn setup_native_896529483318bba5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_896529483318BBA5,
        GROUP_NAME,
        "count_javascript_charset_896529483318bba5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_896529483318bba5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_896529483318bba5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_896529483318bba5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_896529483318bba5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_896529483318bba5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_896529483318bba5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_896529483318bba5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_896529483318bba5)]
    #[bench::space_run(args = (8usize), setup = setup_native_896529483318bba5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_896529483318bba5)]
    #[bench::alternating(args = (10usize), setup = setup_native_896529483318bba5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_896529483318bba5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_896529483318bba5)]
    fn native_896529483318bba5(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_896529483318bba5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_896529483318bba5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_896529483318BBA5,
        GROUP_NAME,
        "count_rust_charset_896529483318bba5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_896529483318bba5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_896529483318bba5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_896529483318bba5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_896529483318bba5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_896529483318bba5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_896529483318bba5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_896529483318bba5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_896529483318bba5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_896529483318bba5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_896529483318bba5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_896529483318bba5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_896529483318bba5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_896529483318bba5)]
    fn rust_896529483318bba5(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_896529483318bba5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_896529483318bba5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_896529483318BBA5,
        GROUP_NAME,
        "count_rust_charset_896529483318bba5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_896529483318bba5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_896529483318bba5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_896529483318bba5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_896529483318bba5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_896529483318bba5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_896529483318bba5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_896529483318bba5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_896529483318bba5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_896529483318bba5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_896529483318bba5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_896529483318bba5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_896529483318bba5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_896529483318bba5)]
    fn reference_896529483318bba5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_896529483318bba5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b15009e32f3539dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B15009E32F3539DD,
        GROUP_NAME,
        "count_javascript_volumes_b15009e32f3539dd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b15009e32f3539dd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b15009e32f3539dd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b15009e32f3539dd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b15009e32f3539dd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b15009e32f3539dd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b15009e32f3539dd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b15009e32f3539dd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b15009e32f3539dd)]
    #[bench::space_run(args = (8usize), setup = setup_native_b15009e32f3539dd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b15009e32f3539dd)]
    #[bench::alternating(args = (10usize), setup = setup_native_b15009e32f3539dd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b15009e32f3539dd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b15009e32f3539dd)]
    fn native_b15009e32f3539dd(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b15009e32f3539dd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b15009e32f3539dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B15009E32F3539DD,
        GROUP_NAME,
        "count_rust_volumes_b15009e32f3539dd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b15009e32f3539dd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b15009e32f3539dd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b15009e32f3539dd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b15009e32f3539dd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b15009e32f3539dd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b15009e32f3539dd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b15009e32f3539dd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b15009e32f3539dd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b15009e32f3539dd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b15009e32f3539dd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b15009e32f3539dd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b15009e32f3539dd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b15009e32f3539dd)]
    fn rust_b15009e32f3539dd(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b15009e32f3539dd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b15009e32f3539dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B15009E32F3539DD,
        GROUP_NAME,
        "count_rust_volumes_b15009e32f3539dd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b15009e32f3539dd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b15009e32f3539dd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b15009e32f3539dd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b15009e32f3539dd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b15009e32f3539dd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b15009e32f3539dd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b15009e32f3539dd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b15009e32f3539dd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b15009e32f3539dd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b15009e32f3539dd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b15009e32f3539dd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b15009e32f3539dd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b15009e32f3539dd)]
    fn reference_b15009e32f3539dd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b15009e32f3539dd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b1b4d932ba5369de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B1B4D932BA5369DE,
        GROUP_NAME,
        "count_javascript_page_reload_b1b4d932ba5369de"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b1b4d932ba5369de)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b1b4d932ba5369de)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b1b4d932ba5369de)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b1b4d932ba5369de)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b1b4d932ba5369de)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b1b4d932ba5369de)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b1b4d932ba5369de)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b1b4d932ba5369de)]
    #[bench::space_run(args = (8usize), setup = setup_native_b1b4d932ba5369de)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b1b4d932ba5369de)]
    #[bench::alternating(args = (10usize), setup = setup_native_b1b4d932ba5369de)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b1b4d932ba5369de)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b1b4d932ba5369de)]
    fn native_b1b4d932ba5369de(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b1b4d932ba5369de"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b1b4d932ba5369de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B1B4D932BA5369DE,
        GROUP_NAME,
        "count_rust_page_reload_b1b4d932ba5369de"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b1b4d932ba5369de)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b1b4d932ba5369de)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b1b4d932ba5369de)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b1b4d932ba5369de)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b1b4d932ba5369de)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b1b4d932ba5369de)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b1b4d932ba5369de)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b1b4d932ba5369de)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b1b4d932ba5369de)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b1b4d932ba5369de)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b1b4d932ba5369de)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b1b4d932ba5369de)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b1b4d932ba5369de)]
    fn rust_b1b4d932ba5369de(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b1b4d932ba5369de"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b1b4d932ba5369de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B1B4D932BA5369DE,
        GROUP_NAME,
        "count_rust_page_reload_b1b4d932ba5369de"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b1b4d932ba5369de)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b1b4d932ba5369de)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b1b4d932ba5369de)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b1b4d932ba5369de)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b1b4d932ba5369de)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b1b4d932ba5369de)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b1b4d932ba5369de)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b1b4d932ba5369de)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b1b4d932ba5369de)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b1b4d932ba5369de)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b1b4d932ba5369de)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b1b4d932ba5369de)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b1b4d932ba5369de)]
    fn reference_b1b4d932ba5369de(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b1b4d932ba5369de"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fe66bad6f69fb9c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FE66BAD6F69FB9C6,
        GROUP_NAME,
        "count_javascript_devtools_listening_on_fe66bad6f69fb9c6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fe66bad6f69fb9c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fe66bad6f69fb9c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fe66bad6f69fb9c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fe66bad6f69fb9c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fe66bad6f69fb9c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fe66bad6f69fb9c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fe66bad6f69fb9c6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fe66bad6f69fb9c6)]
    #[bench::space_run(args = (8usize), setup = setup_native_fe66bad6f69fb9c6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fe66bad6f69fb9c6)]
    #[bench::alternating(args = (10usize), setup = setup_native_fe66bad6f69fb9c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fe66bad6f69fb9c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fe66bad6f69fb9c6)]
    fn native_fe66bad6f69fb9c6(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fe66bad6f69fb9c6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fe66bad6f69fb9c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FE66BAD6F69FB9C6,
        GROUP_NAME,
        "count_rust_devtools_listening_on_fe66bad6f69fb9c6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fe66bad6f69fb9c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fe66bad6f69fb9c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fe66bad6f69fb9c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fe66bad6f69fb9c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fe66bad6f69fb9c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fe66bad6f69fb9c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fe66bad6f69fb9c6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fe66bad6f69fb9c6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fe66bad6f69fb9c6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fe66bad6f69fb9c6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fe66bad6f69fb9c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fe66bad6f69fb9c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fe66bad6f69fb9c6)]
    fn rust_fe66bad6f69fb9c6(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fe66bad6f69fb9c6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fe66bad6f69fb9c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FE66BAD6F69FB9C6,
        GROUP_NAME,
        "count_rust_devtools_listening_on_fe66bad6f69fb9c6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fe66bad6f69fb9c6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fe66bad6f69fb9c6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fe66bad6f69fb9c6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fe66bad6f69fb9c6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fe66bad6f69fb9c6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fe66bad6f69fb9c6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fe66bad6f69fb9c6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fe66bad6f69fb9c6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fe66bad6f69fb9c6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fe66bad6f69fb9c6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fe66bad6f69fb9c6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fe66bad6f69fb9c6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fe66bad6f69fb9c6)]
    fn reference_fe66bad6f69fb9c6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fe66bad6f69fb9c6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_06915beb5e30f0c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_06915BEB5E30F0C0,
        GROUP_NAME,
        "count_javascript_pattern_06915beb5e30f0c0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_06915beb5e30f0c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_06915beb5e30f0c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_06915beb5e30f0c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_06915beb5e30f0c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_06915beb5e30f0c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_06915beb5e30f0c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_06915beb5e30f0c0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_06915beb5e30f0c0)]
    #[bench::space_run(args = (8usize), setup = setup_native_06915beb5e30f0c0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_06915beb5e30f0c0)]
    #[bench::alternating(args = (10usize), setup = setup_native_06915beb5e30f0c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_06915beb5e30f0c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_06915beb5e30f0c0)]
    fn native_06915beb5e30f0c0(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_06915beb5e30f0c0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_06915beb5e30f0c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_06915BEB5E30F0C0,
        GROUP_NAME,
        "count_rust_pattern_06915beb5e30f0c0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_06915beb5e30f0c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_06915beb5e30f0c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_06915beb5e30f0c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_06915beb5e30f0c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_06915beb5e30f0c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_06915beb5e30f0c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_06915beb5e30f0c0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_06915beb5e30f0c0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_06915beb5e30f0c0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_06915beb5e30f0c0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_06915beb5e30f0c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_06915beb5e30f0c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_06915beb5e30f0c0)]
    fn rust_06915beb5e30f0c0(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_06915beb5e30f0c0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_06915beb5e30f0c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_06915BEB5E30F0C0,
        GROUP_NAME,
        "count_rust_pattern_06915beb5e30f0c0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_06915beb5e30f0c0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_06915beb5e30f0c0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_06915beb5e30f0c0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_06915beb5e30f0c0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_06915beb5e30f0c0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_06915beb5e30f0c0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_06915beb5e30f0c0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_06915beb5e30f0c0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_06915beb5e30f0c0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_06915beb5e30f0c0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_06915beb5e30f0c0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_06915beb5e30f0c0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_06915beb5e30f0c0)]
    fn reference_06915beb5e30f0c0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_06915beb5e30f0c0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_87fe49091c983908(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_87FE49091C983908,
        GROUP_NAME,
        "count_javascript_s_d_d_87fe49091c983908"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_87fe49091c983908)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_87fe49091c983908)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_87fe49091c983908)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_87fe49091c983908)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_87fe49091c983908)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_87fe49091c983908)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_87fe49091c983908)]
    #[bench::zero_run(args = (7usize), setup = setup_native_87fe49091c983908)]
    #[bench::space_run(args = (8usize), setup = setup_native_87fe49091c983908)]
    #[bench::newline_run(args = (9usize), setup = setup_native_87fe49091c983908)]
    #[bench::alternating(args = (10usize), setup = setup_native_87fe49091c983908)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_87fe49091c983908)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_87fe49091c983908)]
    fn native_87fe49091c983908(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_87fe49091c983908"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_87fe49091c983908(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_87FE49091C983908, GROUP_NAME, "count_rust_s_d_d_87fe49091c983908")]
    #[bench::empty(args = (0usize), setup = setup_rust_87fe49091c983908)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_87fe49091c983908)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_87fe49091c983908)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_87fe49091c983908)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_87fe49091c983908)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_87fe49091c983908)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_87fe49091c983908)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_87fe49091c983908)]
    #[bench::space_run(args = (8usize), setup = setup_rust_87fe49091c983908)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_87fe49091c983908)]
    #[bench::alternating(args = (10usize), setup = setup_rust_87fe49091c983908)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_87fe49091c983908)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_87fe49091c983908)]
    fn rust_87fe49091c983908(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_87fe49091c983908"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_87fe49091c983908(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_87FE49091C983908,
        GROUP_NAME,
        "count_rust_s_d_d_87fe49091c983908"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_87fe49091c983908)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_87fe49091c983908)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_87fe49091c983908)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_87fe49091c983908)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_87fe49091c983908)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_87fe49091c983908)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_87fe49091c983908)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_87fe49091c983908)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_87fe49091c983908)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_87fe49091c983908)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_87fe49091c983908)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_87fe49091c983908)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_87fe49091c983908)]
    fn reference_87fe49091c983908(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_87fe49091c983908"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4094d6149b312b96(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4094D6149B312B96,
        GROUP_NAME,
        "count_javascript_pattern_4094d6149b312b96"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4094d6149b312b96)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4094d6149b312b96)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4094d6149b312b96)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4094d6149b312b96)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4094d6149b312b96)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4094d6149b312b96)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4094d6149b312b96)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4094d6149b312b96)]
    #[bench::space_run(args = (8usize), setup = setup_native_4094d6149b312b96)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4094d6149b312b96)]
    #[bench::alternating(args = (10usize), setup = setup_native_4094d6149b312b96)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4094d6149b312b96)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4094d6149b312b96)]
    fn native_4094d6149b312b96(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4094d6149b312b96"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4094d6149b312b96(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4094D6149B312B96,
        GROUP_NAME,
        "count_rust_pattern_4094d6149b312b96"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4094d6149b312b96)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4094d6149b312b96)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4094d6149b312b96)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4094d6149b312b96)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4094d6149b312b96)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4094d6149b312b96)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4094d6149b312b96)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4094d6149b312b96)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4094d6149b312b96)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4094d6149b312b96)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4094d6149b312b96)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4094d6149b312b96)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4094d6149b312b96)]
    fn rust_4094d6149b312b96(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4094d6149b312b96"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4094d6149b312b96(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4094D6149B312B96,
        GROUP_NAME,
        "count_rust_pattern_4094d6149b312b96"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4094d6149b312b96)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4094d6149b312b96)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4094d6149b312b96)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4094d6149b312b96)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4094d6149b312b96)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4094d6149b312b96)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4094d6149b312b96)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4094d6149b312b96)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4094d6149b312b96)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4094d6149b312b96)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4094d6149b312b96)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4094d6149b312b96)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4094d6149b312b96)]
    fn reference_4094d6149b312b96(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4094d6149b312b96"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9251203cc940074c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9251203CC940074C,
        GROUP_NAME,
        "count_javascript_langs_9251203cc940074c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9251203cc940074c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9251203cc940074c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9251203cc940074c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9251203cc940074c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9251203cc940074c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9251203cc940074c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9251203cc940074c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9251203cc940074c)]
    #[bench::space_run(args = (8usize), setup = setup_native_9251203cc940074c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9251203cc940074c)]
    #[bench::alternating(args = (10usize), setup = setup_native_9251203cc940074c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9251203cc940074c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9251203cc940074c)]
    fn native_9251203cc940074c(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9251203cc940074c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9251203cc940074c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_9251203CC940074C, GROUP_NAME, "count_rust_langs_9251203cc940074c")]
    #[bench::empty(args = (0usize), setup = setup_rust_9251203cc940074c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9251203cc940074c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9251203cc940074c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9251203cc940074c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9251203cc940074c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9251203cc940074c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9251203cc940074c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9251203cc940074c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9251203cc940074c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9251203cc940074c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9251203cc940074c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9251203cc940074c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9251203cc940074c)]
    fn rust_9251203cc940074c(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9251203cc940074c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9251203cc940074c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9251203CC940074C,
        GROUP_NAME,
        "count_rust_langs_9251203cc940074c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9251203cc940074c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9251203cc940074c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9251203cc940074c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9251203cc940074c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9251203cc940074c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9251203cc940074c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9251203cc940074c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9251203cc940074c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9251203cc940074c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9251203cc940074c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9251203cc940074c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9251203cc940074c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9251203cc940074c)]
    fn reference_9251203cc940074c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9251203cc940074c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6d5cb63828c04345(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6D5CB63828C04345,
        GROUP_NAME,
        "count_javascript_the_requested_module_does_6d5cb63828c04345"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6d5cb63828c04345)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6d5cb63828c04345)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6d5cb63828c04345)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6d5cb63828c04345)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6d5cb63828c04345)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6d5cb63828c04345)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6d5cb63828c04345)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6d5cb63828c04345)]
    #[bench::space_run(args = (8usize), setup = setup_native_6d5cb63828c04345)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6d5cb63828c04345)]
    #[bench::alternating(args = (10usize), setup = setup_native_6d5cb63828c04345)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6d5cb63828c04345)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6d5cb63828c04345)]
    fn native_6d5cb63828c04345(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6d5cb63828c04345"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6d5cb63828c04345(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6D5CB63828C04345,
        GROUP_NAME,
        "count_rust_the_requested_module_does_6d5cb63828c04345"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6d5cb63828c04345)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6d5cb63828c04345)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6d5cb63828c04345)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6d5cb63828c04345)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6d5cb63828c04345)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6d5cb63828c04345)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6d5cb63828c04345)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6d5cb63828c04345)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6d5cb63828c04345)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6d5cb63828c04345)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6d5cb63828c04345)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6d5cb63828c04345)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6d5cb63828c04345)]
    fn rust_6d5cb63828c04345(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6d5cb63828c04345"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6d5cb63828c04345(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6D5CB63828C04345,
        GROUP_NAME,
        "count_rust_the_requested_module_does_6d5cb63828c04345"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6d5cb63828c04345)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6d5cb63828c04345)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6d5cb63828c04345)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6d5cb63828c04345)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6d5cb63828c04345)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6d5cb63828c04345)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6d5cb63828c04345)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6d5cb63828c04345)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6d5cb63828c04345)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6d5cb63828c04345)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6d5cb63828c04345)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6d5cb63828c04345)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6d5cb63828c04345)]
    fn reference_6d5cb63828c04345(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6d5cb63828c04345"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_51fadb6629fc1ef8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_51FADB6629FC1EF8, GROUP_NAME, "count_rust_1_2_51fadb6629fc1ef8")]
    #[bench::empty(args = (0usize), setup = setup_rust_51fadb6629fc1ef8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_51fadb6629fc1ef8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_51fadb6629fc1ef8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_51fadb6629fc1ef8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_51fadb6629fc1ef8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_51fadb6629fc1ef8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_51fadb6629fc1ef8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_51fadb6629fc1ef8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_51fadb6629fc1ef8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_51fadb6629fc1ef8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_51fadb6629fc1ef8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_51fadb6629fc1ef8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_51fadb6629fc1ef8)]
    fn rust_51fadb6629fc1ef8(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_51fadb6629fc1ef8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_51fadb6629fc1ef8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_51FADB6629FC1EF8,
        GROUP_NAME,
        "count_rust_1_2_51fadb6629fc1ef8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_51fadb6629fc1ef8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_51fadb6629fc1ef8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_51fadb6629fc1ef8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_51fadb6629fc1ef8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_51fadb6629fc1ef8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_51fadb6629fc1ef8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_51fadb6629fc1ef8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_51fadb6629fc1ef8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_51fadb6629fc1ef8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_51fadb6629fc1ef8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_51fadb6629fc1ef8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_51fadb6629fc1ef8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_51fadb6629fc1ef8)]
    fn reference_51fadb6629fc1ef8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_51fadb6629fc1ef8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a57787e6d727ebaa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A57787E6D727EBAA,
        GROUP_NAME,
        "count_rust_pattern_a57787e6d727ebaa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a57787e6d727ebaa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a57787e6d727ebaa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a57787e6d727ebaa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a57787e6d727ebaa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a57787e6d727ebaa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a57787e6d727ebaa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a57787e6d727ebaa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a57787e6d727ebaa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a57787e6d727ebaa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a57787e6d727ebaa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a57787e6d727ebaa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a57787e6d727ebaa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a57787e6d727ebaa)]
    fn rust_a57787e6d727ebaa(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a57787e6d727ebaa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a57787e6d727ebaa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A57787E6D727EBAA,
        GROUP_NAME,
        "count_rust_pattern_a57787e6d727ebaa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a57787e6d727ebaa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a57787e6d727ebaa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a57787e6d727ebaa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a57787e6d727ebaa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a57787e6d727ebaa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a57787e6d727ebaa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a57787e6d727ebaa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a57787e6d727ebaa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a57787e6d727ebaa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a57787e6d727ebaa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a57787e6d727ebaa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a57787e6d727ebaa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a57787e6d727ebaa)]
    fn reference_a57787e6d727ebaa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a57787e6d727ebaa"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a9d0e5c1c8400ec1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A9D0E5C1C8400EC1,
        GROUP_NAME,
        "count_javascript_pattern_a9d0e5c1c8400ec1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a9d0e5c1c8400ec1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a9d0e5c1c8400ec1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a9d0e5c1c8400ec1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a9d0e5c1c8400ec1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a9d0e5c1c8400ec1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a9d0e5c1c8400ec1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a9d0e5c1c8400ec1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a9d0e5c1c8400ec1)]
    #[bench::space_run(args = (8usize), setup = setup_native_a9d0e5c1c8400ec1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a9d0e5c1c8400ec1)]
    #[bench::alternating(args = (10usize), setup = setup_native_a9d0e5c1c8400ec1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a9d0e5c1c8400ec1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a9d0e5c1c8400ec1)]
    fn native_a9d0e5c1c8400ec1(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a9d0e5c1c8400ec1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a9d0e5c1c8400ec1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A9D0E5C1C8400EC1,
        GROUP_NAME,
        "count_rust_pattern_a9d0e5c1c8400ec1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a9d0e5c1c8400ec1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a9d0e5c1c8400ec1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a9d0e5c1c8400ec1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a9d0e5c1c8400ec1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a9d0e5c1c8400ec1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a9d0e5c1c8400ec1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a9d0e5c1c8400ec1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a9d0e5c1c8400ec1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a9d0e5c1c8400ec1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a9d0e5c1c8400ec1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a9d0e5c1c8400ec1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a9d0e5c1c8400ec1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a9d0e5c1c8400ec1)]
    fn rust_a9d0e5c1c8400ec1(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a9d0e5c1c8400ec1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a9d0e5c1c8400ec1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A9D0E5C1C8400EC1,
        GROUP_NAME,
        "count_rust_pattern_a9d0e5c1c8400ec1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a9d0e5c1c8400ec1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a9d0e5c1c8400ec1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a9d0e5c1c8400ec1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a9d0e5c1c8400ec1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a9d0e5c1c8400ec1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a9d0e5c1c8400ec1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a9d0e5c1c8400ec1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a9d0e5c1c8400ec1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a9d0e5c1c8400ec1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a9d0e5c1c8400ec1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a9d0e5c1c8400ec1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a9d0e5c1c8400ec1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a9d0e5c1c8400ec1)]
    fn reference_a9d0e5c1c8400ec1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a9d0e5c1c8400ec1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ba92939fd5b2d110(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BA92939FD5B2D110,
        GROUP_NAME,
        "count_javascript_pattern_ba92939fd5b2d110"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ba92939fd5b2d110)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ba92939fd5b2d110)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ba92939fd5b2d110)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ba92939fd5b2d110)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ba92939fd5b2d110)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ba92939fd5b2d110)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ba92939fd5b2d110)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ba92939fd5b2d110)]
    #[bench::space_run(args = (8usize), setup = setup_native_ba92939fd5b2d110)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ba92939fd5b2d110)]
    #[bench::alternating(args = (10usize), setup = setup_native_ba92939fd5b2d110)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ba92939fd5b2d110)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ba92939fd5b2d110)]
    fn native_ba92939fd5b2d110(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ba92939fd5b2d110"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ba92939fd5b2d110(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BA92939FD5B2D110,
        GROUP_NAME,
        "count_rust_pattern_ba92939fd5b2d110"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ba92939fd5b2d110)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ba92939fd5b2d110)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ba92939fd5b2d110)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ba92939fd5b2d110)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ba92939fd5b2d110)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ba92939fd5b2d110)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ba92939fd5b2d110)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ba92939fd5b2d110)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ba92939fd5b2d110)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ba92939fd5b2d110)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ba92939fd5b2d110)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ba92939fd5b2d110)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ba92939fd5b2d110)]
    fn rust_ba92939fd5b2d110(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ba92939fd5b2d110"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ba92939fd5b2d110(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BA92939FD5B2D110,
        GROUP_NAME,
        "count_rust_pattern_ba92939fd5b2d110"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ba92939fd5b2d110)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ba92939fd5b2d110)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ba92939fd5b2d110)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ba92939fd5b2d110)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ba92939fd5b2d110)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ba92939fd5b2d110)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ba92939fd5b2d110)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ba92939fd5b2d110)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ba92939fd5b2d110)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ba92939fd5b2d110)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ba92939fd5b2d110)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ba92939fd5b2d110)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ba92939fd5b2d110)]
    fn reference_ba92939fd5b2d110(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ba92939fd5b2d110"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e2daa0e8d94f4549(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E2DAA0E8D94F4549, GROUP_NAME, "count_rust_class_e2daa0e8d94f4549")]
    #[bench::empty(args = (0usize), setup = setup_rust_e2daa0e8d94f4549)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e2daa0e8d94f4549)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e2daa0e8d94f4549)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e2daa0e8d94f4549)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e2daa0e8d94f4549)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e2daa0e8d94f4549)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e2daa0e8d94f4549)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e2daa0e8d94f4549)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e2daa0e8d94f4549)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e2daa0e8d94f4549)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e2daa0e8d94f4549)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e2daa0e8d94f4549)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e2daa0e8d94f4549)]
    fn rust_e2daa0e8d94f4549(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e2daa0e8d94f4549"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e2daa0e8d94f4549(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E2DAA0E8D94F4549,
        GROUP_NAME,
        "count_rust_class_e2daa0e8d94f4549"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e2daa0e8d94f4549)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e2daa0e8d94f4549)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e2daa0e8d94f4549)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e2daa0e8d94f4549)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e2daa0e8d94f4549)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e2daa0e8d94f4549)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e2daa0e8d94f4549)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e2daa0e8d94f4549)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e2daa0e8d94f4549)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e2daa0e8d94f4549)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e2daa0e8d94f4549)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e2daa0e8d94f4549)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e2daa0e8d94f4549)]
    fn reference_e2daa0e8d94f4549(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e2daa0e8d94f4549"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e6b95072fcdab55a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E6B95072FCDAB55A,
        GROUP_NAME,
        "count_javascript_undefined_tag_e6b95072fcdab55a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e6b95072fcdab55a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e6b95072fcdab55a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e6b95072fcdab55a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e6b95072fcdab55a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e6b95072fcdab55a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e6b95072fcdab55a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e6b95072fcdab55a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e6b95072fcdab55a)]
    #[bench::space_run(args = (8usize), setup = setup_native_e6b95072fcdab55a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e6b95072fcdab55a)]
    #[bench::alternating(args = (10usize), setup = setup_native_e6b95072fcdab55a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e6b95072fcdab55a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e6b95072fcdab55a)]
    fn native_e6b95072fcdab55a(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e6b95072fcdab55a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e6b95072fcdab55a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E6B95072FCDAB55A,
        GROUP_NAME,
        "count_rust_undefined_tag_e6b95072fcdab55a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e6b95072fcdab55a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e6b95072fcdab55a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e6b95072fcdab55a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e6b95072fcdab55a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e6b95072fcdab55a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e6b95072fcdab55a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e6b95072fcdab55a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e6b95072fcdab55a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e6b95072fcdab55a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e6b95072fcdab55a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e6b95072fcdab55a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e6b95072fcdab55a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e6b95072fcdab55a)]
    fn rust_e6b95072fcdab55a(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e6b95072fcdab55a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e6b95072fcdab55a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E6B95072FCDAB55A,
        GROUP_NAME,
        "count_rust_undefined_tag_e6b95072fcdab55a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e6b95072fcdab55a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e6b95072fcdab55a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e6b95072fcdab55a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e6b95072fcdab55a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e6b95072fcdab55a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e6b95072fcdab55a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e6b95072fcdab55a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e6b95072fcdab55a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e6b95072fcdab55a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e6b95072fcdab55a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e6b95072fcdab55a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e6b95072fcdab55a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e6b95072fcdab55a)]
    fn reference_e6b95072fcdab55a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e6b95072fcdab55a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cf4a5eb3b296e3a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CF4A5EB3B296E3A2,
        GROUP_NAME,
        "count_rust_import_cf4a5eb3b296e3a2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cf4a5eb3b296e3a2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cf4a5eb3b296e3a2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cf4a5eb3b296e3a2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cf4a5eb3b296e3a2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cf4a5eb3b296e3a2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cf4a5eb3b296e3a2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cf4a5eb3b296e3a2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cf4a5eb3b296e3a2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cf4a5eb3b296e3a2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cf4a5eb3b296e3a2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cf4a5eb3b296e3a2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cf4a5eb3b296e3a2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cf4a5eb3b296e3a2)]
    fn rust_cf4a5eb3b296e3a2(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cf4a5eb3b296e3a2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cf4a5eb3b296e3a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CF4A5EB3B296E3A2,
        GROUP_NAME,
        "count_rust_import_cf4a5eb3b296e3a2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cf4a5eb3b296e3a2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cf4a5eb3b296e3a2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cf4a5eb3b296e3a2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cf4a5eb3b296e3a2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cf4a5eb3b296e3a2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cf4a5eb3b296e3a2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cf4a5eb3b296e3a2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cf4a5eb3b296e3a2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cf4a5eb3b296e3a2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cf4a5eb3b296e3a2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cf4a5eb3b296e3a2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cf4a5eb3b296e3a2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cf4a5eb3b296e3a2)]
    fn reference_cf4a5eb3b296e3a2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cf4a5eb3b296e3a2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fce7f249cca5570f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FCE7F249CCA5570F,
        GROUP_NAME,
        "count_javascript_require_fce7f249cca5570f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fce7f249cca5570f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fce7f249cca5570f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fce7f249cca5570f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fce7f249cca5570f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fce7f249cca5570f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fce7f249cca5570f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fce7f249cca5570f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fce7f249cca5570f)]
    #[bench::space_run(args = (8usize), setup = setup_native_fce7f249cca5570f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fce7f249cca5570f)]
    #[bench::alternating(args = (10usize), setup = setup_native_fce7f249cca5570f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fce7f249cca5570f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fce7f249cca5570f)]
    fn native_fce7f249cca5570f(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fce7f249cca5570f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fce7f249cca5570f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FCE7F249CCA5570F,
        GROUP_NAME,
        "count_rust_require_fce7f249cca5570f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fce7f249cca5570f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fce7f249cca5570f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fce7f249cca5570f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fce7f249cca5570f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fce7f249cca5570f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fce7f249cca5570f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fce7f249cca5570f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fce7f249cca5570f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fce7f249cca5570f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fce7f249cca5570f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fce7f249cca5570f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fce7f249cca5570f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fce7f249cca5570f)]
    fn rust_fce7f249cca5570f(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fce7f249cca5570f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fce7f249cca5570f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FCE7F249CCA5570F,
        GROUP_NAME,
        "count_rust_require_fce7f249cca5570f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fce7f249cca5570f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fce7f249cca5570f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fce7f249cca5570f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fce7f249cca5570f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fce7f249cca5570f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fce7f249cca5570f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fce7f249cca5570f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fce7f249cca5570f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fce7f249cca5570f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fce7f249cca5570f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fce7f249cca5570f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fce7f249cca5570f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fce7f249cca5570f)]
    fn reference_fce7f249cca5570f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fce7f249cca5570f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8791680f219d6bf1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8791680F219D6BF1,
        GROUP_NAME,
        "count_rust_defineprops_s_s_8791680f219d6bf1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8791680f219d6bf1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8791680f219d6bf1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8791680f219d6bf1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8791680f219d6bf1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8791680f219d6bf1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8791680f219d6bf1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8791680f219d6bf1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8791680f219d6bf1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8791680f219d6bf1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8791680f219d6bf1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8791680f219d6bf1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8791680f219d6bf1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8791680f219d6bf1)]
    fn rust_8791680f219d6bf1(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8791680f219d6bf1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8791680f219d6bf1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8791680F219D6BF1,
        GROUP_NAME,
        "count_rust_defineprops_s_s_8791680f219d6bf1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8791680f219d6bf1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8791680f219d6bf1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8791680f219d6bf1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8791680f219d6bf1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8791680f219d6bf1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8791680f219d6bf1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8791680f219d6bf1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8791680f219d6bf1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8791680f219d6bf1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8791680f219d6bf1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8791680f219d6bf1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8791680f219d6bf1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8791680f219d6bf1)]
    fn reference_8791680f219d6bf1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8791680f219d6bf1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_99334cf4426aa856(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_99334CF4426AA856,
        GROUP_NAME,
        "count_javascript_position_s_d_99334cf4426aa856"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_99334cf4426aa856)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_99334cf4426aa856)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_99334cf4426aa856)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_99334cf4426aa856)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_99334cf4426aa856)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_99334cf4426aa856)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_99334cf4426aa856)]
    #[bench::zero_run(args = (7usize), setup = setup_native_99334cf4426aa856)]
    #[bench::space_run(args = (8usize), setup = setup_native_99334cf4426aa856)]
    #[bench::newline_run(args = (9usize), setup = setup_native_99334cf4426aa856)]
    #[bench::alternating(args = (10usize), setup = setup_native_99334cf4426aa856)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_99334cf4426aa856)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_99334cf4426aa856)]
    fn native_99334cf4426aa856(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_99334cf4426aa856"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_99334cf4426aa856(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_99334CF4426AA856,
        GROUP_NAME,
        "count_rust_position_s_d_99334cf4426aa856"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_99334cf4426aa856)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_99334cf4426aa856)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_99334cf4426aa856)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_99334cf4426aa856)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_99334cf4426aa856)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_99334cf4426aa856)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_99334cf4426aa856)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_99334cf4426aa856)]
    #[bench::space_run(args = (8usize), setup = setup_rust_99334cf4426aa856)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_99334cf4426aa856)]
    #[bench::alternating(args = (10usize), setup = setup_rust_99334cf4426aa856)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_99334cf4426aa856)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_99334cf4426aa856)]
    fn rust_99334cf4426aa856(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_99334cf4426aa856"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_99334cf4426aa856(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_99334CF4426AA856,
        GROUP_NAME,
        "count_rust_position_s_d_99334cf4426aa856"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_99334cf4426aa856)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_99334cf4426aa856)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_99334cf4426aa856)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_99334cf4426aa856)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_99334cf4426aa856)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_99334cf4426aa856)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_99334cf4426aa856)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_99334cf4426aa856)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_99334cf4426aa856)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_99334cf4426aa856)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_99334cf4426aa856)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_99334cf4426aa856)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_99334cf4426aa856)]
    fn reference_99334cf4426aa856(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_99334cf4426aa856"
        );
        std::hint::black_box(result)
    }
    fn setup_native_002181a4e837d1e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_002181A4E837D1E4,
        GROUP_NAME,
        "count_javascript_node_runtime_d_002181a4e837d1e4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_002181a4e837d1e4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_002181a4e837d1e4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_002181a4e837d1e4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_002181a4e837d1e4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_002181a4e837d1e4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_002181a4e837d1e4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_002181a4e837d1e4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_002181a4e837d1e4)]
    #[bench::space_run(args = (8usize), setup = setup_native_002181a4e837d1e4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_002181a4e837d1e4)]
    #[bench::alternating(args = (10usize), setup = setup_native_002181a4e837d1e4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_002181a4e837d1e4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_002181a4e837d1e4)]
    fn native_002181a4e837d1e4(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_002181a4e837d1e4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_002181a4e837d1e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_002181A4E837D1E4,
        GROUP_NAME,
        "count_rust_node_runtime_d_002181a4e837d1e4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_002181a4e837d1e4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_002181a4e837d1e4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_002181a4e837d1e4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_002181a4e837d1e4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_002181a4e837d1e4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_002181a4e837d1e4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_002181a4e837d1e4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_002181a4e837d1e4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_002181a4e837d1e4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_002181a4e837d1e4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_002181a4e837d1e4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_002181a4e837d1e4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_002181a4e837d1e4)]
    fn rust_002181a4e837d1e4(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_002181a4e837d1e4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_002181a4e837d1e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_002181A4E837D1E4,
        GROUP_NAME,
        "count_rust_node_runtime_d_002181a4e837d1e4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_002181a4e837d1e4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_002181a4e837d1e4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_002181a4e837d1e4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_002181a4e837d1e4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_002181a4e837d1e4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_002181a4e837d1e4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_002181a4e837d1e4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_002181a4e837d1e4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_002181a4e837d1e4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_002181a4e837d1e4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_002181a4e837d1e4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_002181a4e837d1e4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_002181a4e837d1e4)]
    fn reference_002181a4e837d1e4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_002181a4e837d1e4"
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
                criterion::BenchmarkId::new(NATIVE_8CC61A39C57A36F4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8cc61a39c57a36f4(regime);
                    bencher.iter(|| native_8cc61a39c57a36f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8CC61A39C57A36F4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8cc61a39c57a36f4(regime);
                    bencher.iter(|| rust_8cc61a39c57a36f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8CC61A39C57A36F4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8cc61a39c57a36f4(regime);
                    bencher.iter(|| reference_8cc61a39c57a36f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_029078C1A6E02FBB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_029078c1a6e02fbb(regime);
                    bencher.iter(|| native_029078c1a6e02fbb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_029078C1A6E02FBB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_029078c1a6e02fbb(regime);
                    bencher.iter(|| rust_029078c1a6e02fbb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_029078C1A6E02FBB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_029078c1a6e02fbb(regime);
                    bencher.iter(|| reference_029078c1a6e02fbb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0D816100B0DD6C7E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0d816100b0dd6c7e(regime);
                    bencher.iter(|| native_0d816100b0dd6c7e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0D816100B0DD6C7E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0d816100b0dd6c7e(regime);
                    bencher.iter(|| rust_0d816100b0dd6c7e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0D816100B0DD6C7E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0d816100b0dd6c7e(regime);
                    bencher.iter(|| reference_0d816100b0dd6c7e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0DBC881193545247.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0dbc881193545247(regime);
                    bencher.iter(|| native_0dbc881193545247(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0DBC881193545247.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0dbc881193545247(regime);
                    bencher.iter(|| rust_0dbc881193545247(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0DBC881193545247.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0dbc881193545247(regime);
                    bencher.iter(|| reference_0dbc881193545247(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1A204F631A771C7F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1a204f631a771c7f(regime);
                    bencher.iter(|| native_1a204f631a771c7f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1A204F631A771C7F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1a204f631a771c7f(regime);
                    bencher.iter(|| rust_1a204f631a771c7f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1A204F631A771C7F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1a204f631a771c7f(regime);
                    bencher.iter(|| reference_1a204f631a771c7f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_76189C20A989D512.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_76189c20a989d512(regime);
                    bencher.iter(|| rust_76189c20a989d512(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_76189C20A989D512.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_76189c20a989d512(regime);
                    bencher.iter(|| reference_76189c20a989d512(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7F9BC445DB769427.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7f9bc445db769427(regime);
                    bencher.iter(|| native_7f9bc445db769427(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7F9BC445DB769427.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7f9bc445db769427(regime);
                    bencher.iter(|| rust_7f9bc445db769427(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7F9BC445DB769427.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7f9bc445db769427(regime);
                    bencher.iter(|| reference_7f9bc445db769427(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BE962FFF54AEEC2A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_be962fff54aeec2a(regime);
                    bencher.iter(|| native_be962fff54aeec2a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BE962FFF54AEEC2A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_be962fff54aeec2a(regime);
                    bencher.iter(|| rust_be962fff54aeec2a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BE962FFF54AEEC2A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_be962fff54aeec2a(regime);
                    bencher.iter(|| reference_be962fff54aeec2a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BED357650878BD1F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bed357650878bd1f(regime);
                    bencher.iter(|| native_bed357650878bd1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BED357650878BD1F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bed357650878bd1f(regime);
                    bencher.iter(|| rust_bed357650878bd1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BED357650878BD1F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bed357650878bd1f(regime);
                    bencher.iter(|| reference_bed357650878bd1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_36A6A4A989512B32.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_36a6a4a989512b32(regime);
                    bencher.iter(|| native_36a6a4a989512b32(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_36A6A4A989512B32.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_36a6a4a989512b32(regime);
                    bencher.iter(|| rust_36a6a4a989512b32(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_36A6A4A989512B32.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_36a6a4a989512b32(regime);
                    bencher.iter(|| reference_36a6a4a989512b32(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_048C3B7D6A6D2208.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_048c3b7d6a6d2208(regime);
                    bencher.iter(|| native_048c3b7d6a6d2208(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_048C3B7D6A6D2208.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_048c3b7d6a6d2208(regime);
                    bencher.iter(|| rust_048c3b7d6a6d2208(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_048C3B7D6A6D2208.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_048c3b7d6a6d2208(regime);
                    bencher.iter(|| reference_048c3b7d6a6d2208(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1549B868F1A28C10.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1549b868f1a28c10(regime);
                    bencher.iter(|| native_1549b868f1a28c10(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1549B868F1A28C10.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1549b868f1a28c10(regime);
                    bencher.iter(|| rust_1549b868f1a28c10(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1549B868F1A28C10.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1549b868f1a28c10(regime);
                    bencher.iter(|| reference_1549b868f1a28c10(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_896529483318BBA5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_896529483318bba5(regime);
                    bencher.iter(|| native_896529483318bba5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_896529483318BBA5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_896529483318bba5(regime);
                    bencher.iter(|| rust_896529483318bba5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_896529483318BBA5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_896529483318bba5(regime);
                    bencher.iter(|| reference_896529483318bba5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B15009E32F3539DD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b15009e32f3539dd(regime);
                    bencher.iter(|| native_b15009e32f3539dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B15009E32F3539DD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b15009e32f3539dd(regime);
                    bencher.iter(|| rust_b15009e32f3539dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B15009E32F3539DD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b15009e32f3539dd(regime);
                    bencher.iter(|| reference_b15009e32f3539dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B1B4D932BA5369DE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b1b4d932ba5369de(regime);
                    bencher.iter(|| native_b1b4d932ba5369de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B1B4D932BA5369DE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b1b4d932ba5369de(regime);
                    bencher.iter(|| rust_b1b4d932ba5369de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B1B4D932BA5369DE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b1b4d932ba5369de(regime);
                    bencher.iter(|| reference_b1b4d932ba5369de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FE66BAD6F69FB9C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fe66bad6f69fb9c6(regime);
                    bencher.iter(|| native_fe66bad6f69fb9c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FE66BAD6F69FB9C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fe66bad6f69fb9c6(regime);
                    bencher.iter(|| rust_fe66bad6f69fb9c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FE66BAD6F69FB9C6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fe66bad6f69fb9c6(regime);
                    bencher.iter(|| reference_fe66bad6f69fb9c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_06915BEB5E30F0C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_06915beb5e30f0c0(regime);
                    bencher.iter(|| native_06915beb5e30f0c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_06915BEB5E30F0C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_06915beb5e30f0c0(regime);
                    bencher.iter(|| rust_06915beb5e30f0c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_06915BEB5E30F0C0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_06915beb5e30f0c0(regime);
                    bencher.iter(|| reference_06915beb5e30f0c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_87FE49091C983908.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_87fe49091c983908(regime);
                    bencher.iter(|| native_87fe49091c983908(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_87FE49091C983908.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_87fe49091c983908(regime);
                    bencher.iter(|| rust_87fe49091c983908(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_87FE49091C983908.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_87fe49091c983908(regime);
                    bencher.iter(|| reference_87fe49091c983908(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4094D6149B312B96.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4094d6149b312b96(regime);
                    bencher.iter(|| native_4094d6149b312b96(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4094D6149B312B96.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4094d6149b312b96(regime);
                    bencher.iter(|| rust_4094d6149b312b96(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4094D6149B312B96.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4094d6149b312b96(regime);
                    bencher.iter(|| reference_4094d6149b312b96(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9251203CC940074C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9251203cc940074c(regime);
                    bencher.iter(|| native_9251203cc940074c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9251203CC940074C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9251203cc940074c(regime);
                    bencher.iter(|| rust_9251203cc940074c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9251203CC940074C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9251203cc940074c(regime);
                    bencher.iter(|| reference_9251203cc940074c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6D5CB63828C04345.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6d5cb63828c04345(regime);
                    bencher.iter(|| native_6d5cb63828c04345(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6D5CB63828C04345.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6d5cb63828c04345(regime);
                    bencher.iter(|| rust_6d5cb63828c04345(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6D5CB63828C04345.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6d5cb63828c04345(regime);
                    bencher.iter(|| reference_6d5cb63828c04345(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_51FADB6629FC1EF8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_51fadb6629fc1ef8(regime);
                    bencher.iter(|| rust_51fadb6629fc1ef8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_51FADB6629FC1EF8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_51fadb6629fc1ef8(regime);
                    bencher.iter(|| reference_51fadb6629fc1ef8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A57787E6D727EBAA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a57787e6d727ebaa(regime);
                    bencher.iter(|| rust_a57787e6d727ebaa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A57787E6D727EBAA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a57787e6d727ebaa(regime);
                    bencher.iter(|| reference_a57787e6d727ebaa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A9D0E5C1C8400EC1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a9d0e5c1c8400ec1(regime);
                    bencher.iter(|| native_a9d0e5c1c8400ec1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A9D0E5C1C8400EC1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a9d0e5c1c8400ec1(regime);
                    bencher.iter(|| rust_a9d0e5c1c8400ec1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A9D0E5C1C8400EC1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a9d0e5c1c8400ec1(regime);
                    bencher.iter(|| reference_a9d0e5c1c8400ec1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BA92939FD5B2D110.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ba92939fd5b2d110(regime);
                    bencher.iter(|| native_ba92939fd5b2d110(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BA92939FD5B2D110.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ba92939fd5b2d110(regime);
                    bencher.iter(|| rust_ba92939fd5b2d110(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BA92939FD5B2D110.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ba92939fd5b2d110(regime);
                    bencher.iter(|| reference_ba92939fd5b2d110(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E2DAA0E8D94F4549.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e2daa0e8d94f4549(regime);
                    bencher.iter(|| rust_e2daa0e8d94f4549(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E2DAA0E8D94F4549.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e2daa0e8d94f4549(regime);
                    bencher.iter(|| reference_e2daa0e8d94f4549(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E6B95072FCDAB55A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e6b95072fcdab55a(regime);
                    bencher.iter(|| native_e6b95072fcdab55a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E6B95072FCDAB55A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e6b95072fcdab55a(regime);
                    bencher.iter(|| rust_e6b95072fcdab55a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E6B95072FCDAB55A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e6b95072fcdab55a(regime);
                    bencher.iter(|| reference_e6b95072fcdab55a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CF4A5EB3B296E3A2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cf4a5eb3b296e3a2(regime);
                    bencher.iter(|| rust_cf4a5eb3b296e3a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CF4A5EB3B296E3A2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cf4a5eb3b296e3a2(regime);
                    bencher.iter(|| reference_cf4a5eb3b296e3a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FCE7F249CCA5570F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fce7f249cca5570f(regime);
                    bencher.iter(|| native_fce7f249cca5570f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FCE7F249CCA5570F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fce7f249cca5570f(regime);
                    bencher.iter(|| rust_fce7f249cca5570f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FCE7F249CCA5570F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fce7f249cca5570f(regime);
                    bencher.iter(|| reference_fce7f249cca5570f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8791680F219D6BF1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8791680f219d6bf1(regime);
                    bencher.iter(|| rust_8791680f219d6bf1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8791680F219D6BF1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8791680f219d6bf1(regime);
                    bencher.iter(|| reference_8791680f219d6bf1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_99334CF4426AA856.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_99334cf4426aa856(regime);
                    bencher.iter(|| native_99334cf4426aa856(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_99334CF4426AA856.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_99334cf4426aa856(regime);
                    bencher.iter(|| rust_99334cf4426aa856(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_99334CF4426AA856.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_99334cf4426aa856(regime);
                    bencher.iter(|| reference_99334cf4426aa856(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_002181A4E837D1E4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_002181a4e837d1e4(regime);
                    bencher.iter(|| native_002181a4e837d1e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_002181A4E837D1E4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_002181a4e837d1e4(regime);
                    bencher.iter(|| rust_002181a4e837d1e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_002181A4E837D1E4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_002181a4e837d1e4(regime);
                    bencher.iter(|| reference_002181a4e837d1e4(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_8CC61A39C57A36F4 , RUST_8CC61A39C57A36F4 , REFERENCE_8CC61A39C57A36F4 , NATIVE_029078C1A6E02FBB , RUST_029078C1A6E02FBB , REFERENCE_029078C1A6E02FBB , NATIVE_0D816100B0DD6C7E , RUST_0D816100B0DD6C7E , REFERENCE_0D816100B0DD6C7E , NATIVE_0DBC881193545247 , RUST_0DBC881193545247 , REFERENCE_0DBC881193545247 , NATIVE_1A204F631A771C7F , RUST_1A204F631A771C7F , REFERENCE_1A204F631A771C7F , RUST_76189C20A989D512 , REFERENCE_76189C20A989D512 , NATIVE_7F9BC445DB769427 , RUST_7F9BC445DB769427 , REFERENCE_7F9BC445DB769427 , NATIVE_BE962FFF54AEEC2A , RUST_BE962FFF54AEEC2A , REFERENCE_BE962FFF54AEEC2A , NATIVE_BED357650878BD1F , RUST_BED357650878BD1F , REFERENCE_BED357650878BD1F , NATIVE_36A6A4A989512B32 , RUST_36A6A4A989512B32 , REFERENCE_36A6A4A989512B32 , NATIVE_048C3B7D6A6D2208 , RUST_048C3B7D6A6D2208 , REFERENCE_048C3B7D6A6D2208 , NATIVE_1549B868F1A28C10 , RUST_1549B868F1A28C10 , REFERENCE_1549B868F1A28C10 , NATIVE_896529483318BBA5 , RUST_896529483318BBA5 , REFERENCE_896529483318BBA5 , NATIVE_B15009E32F3539DD , RUST_B15009E32F3539DD , REFERENCE_B15009E32F3539DD , NATIVE_B1B4D932BA5369DE , RUST_B1B4D932BA5369DE , REFERENCE_B1B4D932BA5369DE , NATIVE_FE66BAD6F69FB9C6 , RUST_FE66BAD6F69FB9C6 , REFERENCE_FE66BAD6F69FB9C6 , NATIVE_06915BEB5E30F0C0 , RUST_06915BEB5E30F0C0 , REFERENCE_06915BEB5E30F0C0 , NATIVE_87FE49091C983908 , RUST_87FE49091C983908 , REFERENCE_87FE49091C983908 , NATIVE_4094D6149B312B96 , RUST_4094D6149B312B96 , REFERENCE_4094D6149B312B96 , NATIVE_9251203CC940074C , RUST_9251203CC940074C , REFERENCE_9251203CC940074C , NATIVE_6D5CB63828C04345 , RUST_6D5CB63828C04345 , REFERENCE_6D5CB63828C04345 , RUST_51FADB6629FC1EF8 , REFERENCE_51FADB6629FC1EF8 , RUST_A57787E6D727EBAA , REFERENCE_A57787E6D727EBAA , NATIVE_A9D0E5C1C8400EC1 , RUST_A9D0E5C1C8400EC1 , REFERENCE_A9D0E5C1C8400EC1 , NATIVE_BA92939FD5B2D110 , RUST_BA92939FD5B2D110 , REFERENCE_BA92939FD5B2D110 , RUST_E2DAA0E8D94F4549 , REFERENCE_E2DAA0E8D94F4549 , NATIVE_E6B95072FCDAB55A , RUST_E6B95072FCDAB55A , REFERENCE_E6B95072FCDAB55A , RUST_CF4A5EB3B296E3A2 , REFERENCE_CF4A5EB3B296E3A2 , NATIVE_FCE7F249CCA5570F , RUST_FCE7F249CCA5570F , REFERENCE_FCE7F249CCA5570F , RUST_8791680F219D6BF1 , REFERENCE_8791680F219D6BF1 , NATIVE_99334CF4426AA856 , RUST_99334CF4426AA856 , REFERENCE_99334CF4426AA856 , NATIVE_002181A4E837D1E4 , RUST_002181A4E837D1E4 , REFERENCE_002181A4E837D1E4] , } , } ,);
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
