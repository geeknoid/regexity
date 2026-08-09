//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_repeat_unicode_anchored_007";
regexity::regex!(Native0, "^data:([^;,]+)", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^data:([^;,]+)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^\\#([A-Fa-f\\d]+)$", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^\\#([A-Fa-f\\d]+)$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^es(\\d+)$", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^es(\\d+)$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^base(\\d+)$", dialect = JavaScript);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^base(\\d+)$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^@([^\\s({;]+)\\s*\\{$", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^@([^\\s({;]+)\\s*\\{$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "^https:\\/\\/([^/]+)\\/(.+?)\\/-\\/archive\\/[^/]+\\/",
    dialect = JavaScript
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "^https:\\/\\/([^/]+)\\/(.+?)\\/-\\/archive\\/[^/]+\\/",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^@([^/]+)\\/([^/]+)$", dialect = JavaScript);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^@([^/]+)\\/([^/]+)$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "^bun-([^-.]+)-([^-.]+)(-musl)?\\.zip$",
    dialect = JavaScript
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "^bun-([^-.]+)-([^-.]+)(-musl)?\\.zip$",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "^eval at ([^(]+) \\((.+):(\\d+):(\\d+)\\)$",
    dialect = JavaScript
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "^eval at ([^(]+) \\((.+):(\\d+):(\\d+)\\)$",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "^https:\\/\\/codeload\\.github\\.com\\/([^/]+)\\/([^/]+)\\/tar\\.gz\\/",
    dialect = JavaScript
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "^https:\\/\\/codeload\\.github\\.com\\/([^/]+)\\/([^/]+)\\/tar\\.gz\\/",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "^https:\\/\\/bitbucket\\.org\\/([^/]+)\\/([^/]+)\\/get\\/",
    dialect = JavaScript
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "^https:\\/\\/bitbucket\\.org\\/([^/]+)\\/([^/]+)\\/get\\/",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "^eval at ([^(]+) \\((.+)\\)$",
    dialect = JavaScript
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^eval at ([^(]+) \\((.+)\\)$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^`([^`]+)` (.*)", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^`([^`]+)` (.*)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^@([^/]+)\\/(.*)$", dialect = JavaScript);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^@([^/]+)\\/(.*)$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^--([^=]+)=([\\s\\S]*)$", dialect = JavaScript);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^--([^=]+)=([\\s\\S]*)$", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^Revert \"(.+)\"", dialect = JavaScript);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^Revert \"(.+)\"", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^Inst (\\S+) ", dialect = JavaScript);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^Inst (\\S+) ", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^git\\+([^:]+):", dialect = JavaScript);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^git\\+([^:]+):", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^builtin<([^>]+)>$", dialect = JavaScript);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^builtin<([^>]+)>$", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "^- \\[Snapshot\\]\\(([^)]+)\\)$",
    dialect = JavaScript
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^- \\[Snapshot\\]\\(([^)]+)\\)$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^\\((.+)\\)$", dialect = JavaScript);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^\\((.+)\\)$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^f(\\d+)e\\d+$", dialect = JavaScript);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^f(\\d+)e\\d+$", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "^\"([^\"]+)\"\\s*:\\s*([a-zA-Z]+)\\s*$",
    dialect = JavaScript
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "^\"([^\"]+)\"\\s*:\\s*([a-zA-Z]+)\\s*$",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^---(.*?)^---", dialect = JavaScript);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^---(.*?)^---", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "^diff --git a\\/(.*?) b\\/(.*?)\\s*$",
    dialect = JavaScript
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "^diff --git a\\/(.*?) b\\/(.*?)\\s*$",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "^\"(?<variable>.*?)\" is not declared in this file$",
    dialect = JavaScript
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "^\"(?<variable>.*?)\" is not declared in this file$",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^@yarnpkg\\/plugin-(.*)$", dialect = JavaScript);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^@yarnpkg\\/plugin-(.*)$", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^\\n\\/\\/(.*)$", dialect = JavaScript);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^\\n\\/\\/(.*)$", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^\\/(.*)\\/([gi]*)$", dialect = JavaScript);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^\\/(.*)\\/([gi]*)$", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^\\/(.*)\\/([igm]*)$", dialect = JavaScript);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^\\/(.*)\\/([igm]*)$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^\\/(.*)\\/([yugi]*)$", dialect = JavaScript);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^\\/(.*)\\/([yugi]*)$", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^\\/(.*)\\/([a-z]*)$", dialect = JavaScript);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^\\/(.*)\\/([a-z]*)$", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 12447usize,
        id: "ad9421f7c4addfd8",
        pattern: "^data:([^;,]+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/TemplatedPathPlugin.js",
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
        index: 11691usize,
        id: "af993f3b003709a8",
        pattern: "^\\#([A-Fa-f\\d]+)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/math/Color.js",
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
        index: 12491usize,
        id: "c983da5632cf0d89",
        pattern: "^es(\\d+)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/config/target.js",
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
        index: 12395usize,
        id: "d2555ac6648f14b0",
        pattern: "^base(\\d+)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/TemplatedPathPlugin.js",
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
        index: 10635usize,
        id: "48a814266a64405c",
        pattern: "^@([^\\s({;]+)\\s*\\{$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/syntax.js",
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
        index: 12615usize,
        id: "fb6bcb398bcadbb6",
        pattern: "^https:\\/\\/([^/]+)\\/(.+?)\\/-\\/archive\\/[^/]+\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/building/policy/src/index.ts",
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
        index: 10633usize,
        id: "bea0804e92591aa2",
        pattern: "^@([^/]+)\\/([^/]+)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/global/packages/src/scanGlobalPackages.ts",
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
        index: 12411usize,
        id: "60880626b28d1067",
        pattern: "^bun-([^-.]+)-([^-.]+)(-musl)?\\.zip$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/engine/runtime/bun-resolver/src/index.ts",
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
        index: 12494usize,
        id: "a82469a6bbf18d01",
        pattern: "^eval at ([^(]+) \\((.+):(\\d+):(\\d+)\\)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/jest-source-map/src/SourceMapSupport.ts",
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
        index: 12619usize,
        id: "2924d1d844673ffb",
        pattern: "^https:\\/\\/codeload\\.github\\.com\\/([^/]+)\\/([^/]+)\\/tar\\.gz\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/building/policy/src/index.ts",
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
        index: 12618usize,
        id: "be4fd5b9f6fc8da7",
        pattern: "^https:\\/\\/bitbucket\\.org\\/([^/]+)\\/([^/]+)\\/get\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/building/policy/src/index.ts",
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
        index: 12495usize,
        id: "de1b8249551246d5",
        pattern: "^eval at ([^(]+) \\((.+)\\)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/jest-source-map/src/SourceMapSupport.ts",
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
        index: 12364usize,
        id: "e6ba14ac94b37388",
        pattern: "^`([^`]+)` (.*)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/utils/doclint/api_parser.js",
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
        index: 10632usize,
        id: "3a5a27c634f9648a",
        pattern: "^@([^/]+)\\/(.*)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/shared/naming.js",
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
        index: 10308usize,
        id: "8419a431675d6566",
        pattern: "^--([^=]+)=([\\s\\S]*)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright-core/src/tools/cli-client/minimist.ts",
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
        index: 10839usize,
        id: "0e20c440f6d21833",
        pattern: "^Revert \"(.+)\"",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/utils/changelog.js",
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
        index: 10785usize,
        id: "c8b92398602acd20",
        pattern: "^Inst (\\S+) ",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright-core/src/server/registry/dependencies.ts",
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
        index: 12545usize,
        id: "f2a5cd7e7c0c3da8",
        pattern: "^git\\+([^:]+):",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/plugin-git/sources/utils/normalizeRepoUrl.ts",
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
        index: 12408usize,
        id: "165442c442cc287e",
        pattern: "^builtin<([^>]+)>$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/plugin-patch/sources/patchUtils.ts",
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
        index: 10294usize,
        id: "5be96c32528b2e36",
        pattern: "^- \\[Snapshot\\]\\(([^)]+)\\)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright-core/src/tools/backend/response.ts",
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
        index: 11724usize,
        id: "ae60c06f6ebfc5a8",
        pattern: "^\\((.+)\\)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/util/semver.js",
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
        index: 12507usize,
        id: "5e015dfe104f0619",
        pattern: "^f(\\d+)e\\d+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright-core/src/server/frameSelectors.ts",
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
        index: 8621usize,
        id: "d69fccb4606896ae",
        pattern: "^\"([^\"]+)\"\\s*:\\s*([a-zA-Z]+)\\s*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/.changeset/changeset-validate.mjs",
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
        index: 10314usize,
        id: "a05a848264ee2469",
        pattern: "^---(.*?)^---",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/vite-plugin-astro/utils.ts",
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
        index: 12473usize,
        id: "b1cec10fa8839cd8",
        pattern: "^diff --git a\\/(.*?) b\\/(.*?)\\s*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/plugin-patch/sources/tools/parse.ts",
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
        index: 8618usize,
        id: "86be26f07651f11a",
        pattern: "^\"(?<variable>.*?)\" is not declared in this file$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/scripts/generate-unused-typescript-specifiers.js",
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
        index: 10667usize,
        id: "4ba49744e2577f3f",
        pattern: "^@yarnpkg\\/plugin-(.*)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-cli/sources/lib.ts",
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
        index: 12008usize,
        id: "68aa3c6da9aa78a8",
        pattern: "^\\n\\/\\/(.*)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/SourceMapDevToolPlugin.js",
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
        index: 11810usize,
        id: "121b98a2f5ebbca1",
        pattern: "^\\/(.*)\\/([gi]*)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright/src/util.ts",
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
        index: 11811usize,
        id: "67bacb91cf408078",
        pattern: "^\\/(.*)\\/([igm]*)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/locatorGenerators.ts",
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
        index: 11812usize,
        id: "a8362317965631df",
        pattern: "^\\/(.*)\\/([yugi]*)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/cli.js",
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
        index: 11809usize,
        id: "acbb5bd103838aff",
        pattern: "^\\/(.*)\\/([a-z]*)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright-core/src/tools/backend/find.ts",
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
    fn setup_rust_ad9421f7c4addfd8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_AD9421F7C4ADDFD8, GROUP_NAME, "count_rust_data_ad9421f7c4addfd8")]
    #[bench::empty(args = (0usize), setup = setup_rust_ad9421f7c4addfd8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ad9421f7c4addfd8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ad9421f7c4addfd8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ad9421f7c4addfd8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ad9421f7c4addfd8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ad9421f7c4addfd8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ad9421f7c4addfd8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ad9421f7c4addfd8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ad9421f7c4addfd8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ad9421f7c4addfd8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ad9421f7c4addfd8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ad9421f7c4addfd8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ad9421f7c4addfd8)]
    fn rust_ad9421f7c4addfd8(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ad9421f7c4addfd8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ad9421f7c4addfd8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AD9421F7C4ADDFD8,
        GROUP_NAME,
        "count_rust_data_ad9421f7c4addfd8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ad9421f7c4addfd8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ad9421f7c4addfd8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ad9421f7c4addfd8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ad9421f7c4addfd8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ad9421f7c4addfd8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ad9421f7c4addfd8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ad9421f7c4addfd8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ad9421f7c4addfd8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ad9421f7c4addfd8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ad9421f7c4addfd8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ad9421f7c4addfd8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ad9421f7c4addfd8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ad9421f7c4addfd8)]
    fn reference_ad9421f7c4addfd8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ad9421f7c4addfd8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_af993f3b003709a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AF993F3B003709A8,
        GROUP_NAME,
        "count_javascript_a_fa_f_d_af993f3b003709a8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_af993f3b003709a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_af993f3b003709a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_af993f3b003709a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_af993f3b003709a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_af993f3b003709a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_af993f3b003709a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_af993f3b003709a8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_af993f3b003709a8)]
    #[bench::space_run(args = (8usize), setup = setup_native_af993f3b003709a8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_af993f3b003709a8)]
    #[bench::alternating(args = (10usize), setup = setup_native_af993f3b003709a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_af993f3b003709a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_af993f3b003709a8)]
    fn native_af993f3b003709a8(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_af993f3b003709a8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_af993f3b003709a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AF993F3B003709A8,
        GROUP_NAME,
        "count_rust_a_fa_f_d_af993f3b003709a8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_af993f3b003709a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_af993f3b003709a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_af993f3b003709a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_af993f3b003709a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_af993f3b003709a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_af993f3b003709a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_af993f3b003709a8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_af993f3b003709a8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_af993f3b003709a8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_af993f3b003709a8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_af993f3b003709a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_af993f3b003709a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_af993f3b003709a8)]
    fn rust_af993f3b003709a8(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_af993f3b003709a8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_af993f3b003709a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AF993F3B003709A8,
        GROUP_NAME,
        "count_rust_a_fa_f_d_af993f3b003709a8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_af993f3b003709a8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_af993f3b003709a8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_af993f3b003709a8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_af993f3b003709a8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_af993f3b003709a8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_af993f3b003709a8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_af993f3b003709a8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_af993f3b003709a8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_af993f3b003709a8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_af993f3b003709a8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_af993f3b003709a8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_af993f3b003709a8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_af993f3b003709a8)]
    fn reference_af993f3b003709a8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_af993f3b003709a8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c983da5632cf0d89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C983DA5632CF0D89,
        GROUP_NAME,
        "count_javascript_es_d_c983da5632cf0d89"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c983da5632cf0d89)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c983da5632cf0d89)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c983da5632cf0d89)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c983da5632cf0d89)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c983da5632cf0d89)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c983da5632cf0d89)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c983da5632cf0d89)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c983da5632cf0d89)]
    #[bench::space_run(args = (8usize), setup = setup_native_c983da5632cf0d89)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c983da5632cf0d89)]
    #[bench::alternating(args = (10usize), setup = setup_native_c983da5632cf0d89)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c983da5632cf0d89)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c983da5632cf0d89)]
    fn native_c983da5632cf0d89(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c983da5632cf0d89"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c983da5632cf0d89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C983DA5632CF0D89, GROUP_NAME, "count_rust_es_d_c983da5632cf0d89")]
    #[bench::empty(args = (0usize), setup = setup_rust_c983da5632cf0d89)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c983da5632cf0d89)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c983da5632cf0d89)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c983da5632cf0d89)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c983da5632cf0d89)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c983da5632cf0d89)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c983da5632cf0d89)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c983da5632cf0d89)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c983da5632cf0d89)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c983da5632cf0d89)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c983da5632cf0d89)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c983da5632cf0d89)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c983da5632cf0d89)]
    fn rust_c983da5632cf0d89(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c983da5632cf0d89"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c983da5632cf0d89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C983DA5632CF0D89,
        GROUP_NAME,
        "count_rust_es_d_c983da5632cf0d89"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c983da5632cf0d89)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c983da5632cf0d89)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c983da5632cf0d89)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c983da5632cf0d89)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c983da5632cf0d89)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c983da5632cf0d89)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c983da5632cf0d89)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c983da5632cf0d89)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c983da5632cf0d89)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c983da5632cf0d89)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c983da5632cf0d89)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c983da5632cf0d89)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c983da5632cf0d89)]
    fn reference_c983da5632cf0d89(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c983da5632cf0d89"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d2555ac6648f14b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D2555AC6648F14B0,
        GROUP_NAME,
        "count_javascript_base_d_d2555ac6648f14b0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d2555ac6648f14b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d2555ac6648f14b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d2555ac6648f14b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d2555ac6648f14b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d2555ac6648f14b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d2555ac6648f14b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d2555ac6648f14b0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d2555ac6648f14b0)]
    #[bench::space_run(args = (8usize), setup = setup_native_d2555ac6648f14b0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d2555ac6648f14b0)]
    #[bench::alternating(args = (10usize), setup = setup_native_d2555ac6648f14b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d2555ac6648f14b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d2555ac6648f14b0)]
    fn native_d2555ac6648f14b0(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d2555ac6648f14b0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d2555ac6648f14b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D2555AC6648F14B0,
        GROUP_NAME,
        "count_rust_base_d_d2555ac6648f14b0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d2555ac6648f14b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d2555ac6648f14b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d2555ac6648f14b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d2555ac6648f14b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d2555ac6648f14b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d2555ac6648f14b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d2555ac6648f14b0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d2555ac6648f14b0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d2555ac6648f14b0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d2555ac6648f14b0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d2555ac6648f14b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d2555ac6648f14b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d2555ac6648f14b0)]
    fn rust_d2555ac6648f14b0(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d2555ac6648f14b0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d2555ac6648f14b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D2555AC6648F14B0,
        GROUP_NAME,
        "count_rust_base_d_d2555ac6648f14b0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d2555ac6648f14b0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d2555ac6648f14b0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d2555ac6648f14b0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d2555ac6648f14b0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d2555ac6648f14b0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d2555ac6648f14b0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d2555ac6648f14b0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d2555ac6648f14b0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d2555ac6648f14b0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d2555ac6648f14b0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d2555ac6648f14b0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d2555ac6648f14b0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d2555ac6648f14b0)]
    fn reference_d2555ac6648f14b0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d2555ac6648f14b0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_48a814266a64405c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_48A814266A64405C,
        GROUP_NAME,
        "count_javascript_s_s_48a814266a64405c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_48a814266a64405c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_48a814266a64405c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_48a814266a64405c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_48a814266a64405c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_48a814266a64405c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_48a814266a64405c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_48a814266a64405c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_48a814266a64405c)]
    #[bench::space_run(args = (8usize), setup = setup_native_48a814266a64405c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_48a814266a64405c)]
    #[bench::alternating(args = (10usize), setup = setup_native_48a814266a64405c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_48a814266a64405c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_48a814266a64405c)]
    fn native_48a814266a64405c(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_48a814266a64405c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_48a814266a64405c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_48A814266A64405C, GROUP_NAME, "count_rust_s_s_48a814266a64405c")]
    #[bench::empty(args = (0usize), setup = setup_rust_48a814266a64405c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_48a814266a64405c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_48a814266a64405c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_48a814266a64405c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_48a814266a64405c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_48a814266a64405c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_48a814266a64405c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_48a814266a64405c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_48a814266a64405c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_48a814266a64405c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_48a814266a64405c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_48a814266a64405c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_48a814266a64405c)]
    fn rust_48a814266a64405c(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_48a814266a64405c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_48a814266a64405c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_48A814266A64405C,
        GROUP_NAME,
        "count_rust_s_s_48a814266a64405c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_48a814266a64405c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_48a814266a64405c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_48a814266a64405c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_48a814266a64405c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_48a814266a64405c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_48a814266a64405c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_48a814266a64405c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_48a814266a64405c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_48a814266a64405c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_48a814266a64405c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_48a814266a64405c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_48a814266a64405c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_48a814266a64405c)]
    fn reference_48a814266a64405c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_48a814266a64405c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fb6bcb398bcadbb6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FB6BCB398BCADBB6,
        GROUP_NAME,
        "count_javascript_https_archive_fb6bcb398bcadbb6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fb6bcb398bcadbb6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fb6bcb398bcadbb6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fb6bcb398bcadbb6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fb6bcb398bcadbb6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fb6bcb398bcadbb6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fb6bcb398bcadbb6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fb6bcb398bcadbb6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fb6bcb398bcadbb6)]
    #[bench::space_run(args = (8usize), setup = setup_native_fb6bcb398bcadbb6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fb6bcb398bcadbb6)]
    #[bench::alternating(args = (10usize), setup = setup_native_fb6bcb398bcadbb6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fb6bcb398bcadbb6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fb6bcb398bcadbb6)]
    fn native_fb6bcb398bcadbb6(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fb6bcb398bcadbb6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fb6bcb398bcadbb6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FB6BCB398BCADBB6,
        GROUP_NAME,
        "count_rust_https_archive_fb6bcb398bcadbb6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fb6bcb398bcadbb6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fb6bcb398bcadbb6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fb6bcb398bcadbb6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fb6bcb398bcadbb6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fb6bcb398bcadbb6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fb6bcb398bcadbb6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fb6bcb398bcadbb6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fb6bcb398bcadbb6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fb6bcb398bcadbb6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fb6bcb398bcadbb6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fb6bcb398bcadbb6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fb6bcb398bcadbb6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fb6bcb398bcadbb6)]
    fn rust_fb6bcb398bcadbb6(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fb6bcb398bcadbb6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fb6bcb398bcadbb6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FB6BCB398BCADBB6,
        GROUP_NAME,
        "count_rust_https_archive_fb6bcb398bcadbb6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fb6bcb398bcadbb6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fb6bcb398bcadbb6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fb6bcb398bcadbb6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fb6bcb398bcadbb6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fb6bcb398bcadbb6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fb6bcb398bcadbb6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fb6bcb398bcadbb6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fb6bcb398bcadbb6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fb6bcb398bcadbb6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fb6bcb398bcadbb6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fb6bcb398bcadbb6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fb6bcb398bcadbb6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fb6bcb398bcadbb6)]
    fn reference_fb6bcb398bcadbb6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fb6bcb398bcadbb6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bea0804e92591aa2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BEA0804E92591AA2,
        GROUP_NAME,
        "count_rust_pattern_bea0804e92591aa2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bea0804e92591aa2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bea0804e92591aa2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bea0804e92591aa2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bea0804e92591aa2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bea0804e92591aa2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bea0804e92591aa2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bea0804e92591aa2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bea0804e92591aa2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bea0804e92591aa2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bea0804e92591aa2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bea0804e92591aa2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bea0804e92591aa2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bea0804e92591aa2)]
    fn rust_bea0804e92591aa2(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bea0804e92591aa2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bea0804e92591aa2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BEA0804E92591AA2,
        GROUP_NAME,
        "count_rust_pattern_bea0804e92591aa2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bea0804e92591aa2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bea0804e92591aa2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bea0804e92591aa2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bea0804e92591aa2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bea0804e92591aa2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bea0804e92591aa2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bea0804e92591aa2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bea0804e92591aa2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bea0804e92591aa2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bea0804e92591aa2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bea0804e92591aa2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bea0804e92591aa2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bea0804e92591aa2)]
    fn reference_bea0804e92591aa2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bea0804e92591aa2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_60880626b28d1067(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_60880626B28D1067,
        GROUP_NAME,
        "count_rust_bun_musl_zip_60880626b28d1067"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_60880626b28d1067)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_60880626b28d1067)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_60880626b28d1067)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_60880626b28d1067)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_60880626b28d1067)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_60880626b28d1067)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_60880626b28d1067)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_60880626b28d1067)]
    #[bench::space_run(args = (8usize), setup = setup_rust_60880626b28d1067)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_60880626b28d1067)]
    #[bench::alternating(args = (10usize), setup = setup_rust_60880626b28d1067)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_60880626b28d1067)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_60880626b28d1067)]
    fn rust_60880626b28d1067(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_60880626b28d1067"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_60880626b28d1067(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_60880626B28D1067,
        GROUP_NAME,
        "count_rust_bun_musl_zip_60880626b28d1067"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_60880626b28d1067)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_60880626b28d1067)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_60880626b28d1067)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_60880626b28d1067)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_60880626b28d1067)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_60880626b28d1067)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_60880626b28d1067)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_60880626b28d1067)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_60880626b28d1067)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_60880626b28d1067)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_60880626b28d1067)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_60880626b28d1067)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_60880626b28d1067)]
    fn reference_60880626b28d1067(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_60880626b28d1067"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a82469a6bbf18d01(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A82469A6BBF18D01,
        GROUP_NAME,
        "count_javascript_eval_at_d_d_a82469a6bbf18d01"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a82469a6bbf18d01)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a82469a6bbf18d01)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a82469a6bbf18d01)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a82469a6bbf18d01)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a82469a6bbf18d01)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a82469a6bbf18d01)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a82469a6bbf18d01)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a82469a6bbf18d01)]
    #[bench::space_run(args = (8usize), setup = setup_native_a82469a6bbf18d01)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a82469a6bbf18d01)]
    #[bench::alternating(args = (10usize), setup = setup_native_a82469a6bbf18d01)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a82469a6bbf18d01)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a82469a6bbf18d01)]
    fn native_a82469a6bbf18d01(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a82469a6bbf18d01"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a82469a6bbf18d01(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A82469A6BBF18D01,
        GROUP_NAME,
        "count_rust_eval_at_d_d_a82469a6bbf18d01"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a82469a6bbf18d01)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a82469a6bbf18d01)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a82469a6bbf18d01)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a82469a6bbf18d01)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a82469a6bbf18d01)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a82469a6bbf18d01)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a82469a6bbf18d01)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a82469a6bbf18d01)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a82469a6bbf18d01)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a82469a6bbf18d01)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a82469a6bbf18d01)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a82469a6bbf18d01)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a82469a6bbf18d01)]
    fn rust_a82469a6bbf18d01(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a82469a6bbf18d01"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a82469a6bbf18d01(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A82469A6BBF18D01,
        GROUP_NAME,
        "count_rust_eval_at_d_d_a82469a6bbf18d01"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a82469a6bbf18d01)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a82469a6bbf18d01)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a82469a6bbf18d01)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a82469a6bbf18d01)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a82469a6bbf18d01)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a82469a6bbf18d01)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a82469a6bbf18d01)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a82469a6bbf18d01)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a82469a6bbf18d01)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a82469a6bbf18d01)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a82469a6bbf18d01)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a82469a6bbf18d01)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a82469a6bbf18d01)]
    fn reference_a82469a6bbf18d01(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a82469a6bbf18d01"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2924d1d844673ffb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2924D1D844673FFB,
        GROUP_NAME,
        "count_rust_https_codeload_github_com_2924d1d844673ffb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2924d1d844673ffb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2924d1d844673ffb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2924d1d844673ffb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2924d1d844673ffb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2924d1d844673ffb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2924d1d844673ffb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2924d1d844673ffb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2924d1d844673ffb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2924d1d844673ffb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2924d1d844673ffb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2924d1d844673ffb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2924d1d844673ffb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2924d1d844673ffb)]
    fn rust_2924d1d844673ffb(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2924d1d844673ffb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2924d1d844673ffb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2924D1D844673FFB,
        GROUP_NAME,
        "count_rust_https_codeload_github_com_2924d1d844673ffb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2924d1d844673ffb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2924d1d844673ffb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2924d1d844673ffb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2924d1d844673ffb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2924d1d844673ffb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2924d1d844673ffb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2924d1d844673ffb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2924d1d844673ffb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2924d1d844673ffb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2924d1d844673ffb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2924d1d844673ffb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2924d1d844673ffb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2924d1d844673ffb)]
    fn reference_2924d1d844673ffb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2924d1d844673ffb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_be4fd5b9f6fc8da7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BE4FD5B9F6FC8DA7,
        GROUP_NAME,
        "count_rust_https_bitbucket_org_get_be4fd5b9f6fc8da7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_be4fd5b9f6fc8da7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_be4fd5b9f6fc8da7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_be4fd5b9f6fc8da7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_be4fd5b9f6fc8da7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_be4fd5b9f6fc8da7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_be4fd5b9f6fc8da7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_be4fd5b9f6fc8da7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_be4fd5b9f6fc8da7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_be4fd5b9f6fc8da7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_be4fd5b9f6fc8da7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_be4fd5b9f6fc8da7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_be4fd5b9f6fc8da7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_be4fd5b9f6fc8da7)]
    fn rust_be4fd5b9f6fc8da7(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_be4fd5b9f6fc8da7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_be4fd5b9f6fc8da7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BE4FD5B9F6FC8DA7,
        GROUP_NAME,
        "count_rust_https_bitbucket_org_get_be4fd5b9f6fc8da7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_be4fd5b9f6fc8da7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_be4fd5b9f6fc8da7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_be4fd5b9f6fc8da7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_be4fd5b9f6fc8da7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_be4fd5b9f6fc8da7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_be4fd5b9f6fc8da7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_be4fd5b9f6fc8da7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_be4fd5b9f6fc8da7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_be4fd5b9f6fc8da7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_be4fd5b9f6fc8da7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_be4fd5b9f6fc8da7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_be4fd5b9f6fc8da7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_be4fd5b9f6fc8da7)]
    fn reference_be4fd5b9f6fc8da7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_be4fd5b9f6fc8da7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_de1b8249551246d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DE1B8249551246D5,
        GROUP_NAME,
        "count_javascript_eval_at_de1b8249551246d5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_de1b8249551246d5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_de1b8249551246d5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_de1b8249551246d5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_de1b8249551246d5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_de1b8249551246d5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_de1b8249551246d5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_de1b8249551246d5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_de1b8249551246d5)]
    #[bench::space_run(args = (8usize), setup = setup_native_de1b8249551246d5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_de1b8249551246d5)]
    #[bench::alternating(args = (10usize), setup = setup_native_de1b8249551246d5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_de1b8249551246d5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_de1b8249551246d5)]
    fn native_de1b8249551246d5(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_de1b8249551246d5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_de1b8249551246d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DE1B8249551246D5,
        GROUP_NAME,
        "count_rust_eval_at_de1b8249551246d5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_de1b8249551246d5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_de1b8249551246d5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_de1b8249551246d5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_de1b8249551246d5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_de1b8249551246d5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_de1b8249551246d5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_de1b8249551246d5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_de1b8249551246d5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_de1b8249551246d5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_de1b8249551246d5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_de1b8249551246d5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_de1b8249551246d5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_de1b8249551246d5)]
    fn rust_de1b8249551246d5(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_de1b8249551246d5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_de1b8249551246d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DE1B8249551246D5,
        GROUP_NAME,
        "count_rust_eval_at_de1b8249551246d5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_de1b8249551246d5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_de1b8249551246d5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_de1b8249551246d5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_de1b8249551246d5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_de1b8249551246d5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_de1b8249551246d5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_de1b8249551246d5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_de1b8249551246d5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_de1b8249551246d5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_de1b8249551246d5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_de1b8249551246d5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_de1b8249551246d5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_de1b8249551246d5)]
    fn reference_de1b8249551246d5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_de1b8249551246d5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e6ba14ac94b37388(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E6BA14AC94B37388,
        GROUP_NAME,
        "count_javascript_pattern_e6ba14ac94b37388"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e6ba14ac94b37388)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e6ba14ac94b37388)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e6ba14ac94b37388)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e6ba14ac94b37388)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e6ba14ac94b37388)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e6ba14ac94b37388)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e6ba14ac94b37388)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e6ba14ac94b37388)]
    #[bench::space_run(args = (8usize), setup = setup_native_e6ba14ac94b37388)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e6ba14ac94b37388)]
    #[bench::alternating(args = (10usize), setup = setup_native_e6ba14ac94b37388)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e6ba14ac94b37388)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e6ba14ac94b37388)]
    fn native_e6ba14ac94b37388(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e6ba14ac94b37388"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e6ba14ac94b37388(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E6BA14AC94B37388,
        GROUP_NAME,
        "count_rust_pattern_e6ba14ac94b37388"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e6ba14ac94b37388)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e6ba14ac94b37388)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e6ba14ac94b37388)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e6ba14ac94b37388)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e6ba14ac94b37388)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e6ba14ac94b37388)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e6ba14ac94b37388)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e6ba14ac94b37388)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e6ba14ac94b37388)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e6ba14ac94b37388)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e6ba14ac94b37388)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e6ba14ac94b37388)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e6ba14ac94b37388)]
    fn rust_e6ba14ac94b37388(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e6ba14ac94b37388"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e6ba14ac94b37388(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E6BA14AC94B37388,
        GROUP_NAME,
        "count_rust_pattern_e6ba14ac94b37388"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e6ba14ac94b37388)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e6ba14ac94b37388)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e6ba14ac94b37388)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e6ba14ac94b37388)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e6ba14ac94b37388)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e6ba14ac94b37388)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e6ba14ac94b37388)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e6ba14ac94b37388)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e6ba14ac94b37388)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e6ba14ac94b37388)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e6ba14ac94b37388)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e6ba14ac94b37388)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e6ba14ac94b37388)]
    fn reference_e6ba14ac94b37388(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e6ba14ac94b37388"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3a5a27c634f9648a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3A5A27C634F9648A,
        GROUP_NAME,
        "count_javascript_pattern_3a5a27c634f9648a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3a5a27c634f9648a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3a5a27c634f9648a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3a5a27c634f9648a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3a5a27c634f9648a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3a5a27c634f9648a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3a5a27c634f9648a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3a5a27c634f9648a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3a5a27c634f9648a)]
    #[bench::space_run(args = (8usize), setup = setup_native_3a5a27c634f9648a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3a5a27c634f9648a)]
    #[bench::alternating(args = (10usize), setup = setup_native_3a5a27c634f9648a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3a5a27c634f9648a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3a5a27c634f9648a)]
    fn native_3a5a27c634f9648a(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3a5a27c634f9648a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3a5a27c634f9648a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3A5A27C634F9648A,
        GROUP_NAME,
        "count_rust_pattern_3a5a27c634f9648a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3a5a27c634f9648a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3a5a27c634f9648a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3a5a27c634f9648a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3a5a27c634f9648a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3a5a27c634f9648a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3a5a27c634f9648a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3a5a27c634f9648a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3a5a27c634f9648a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3a5a27c634f9648a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3a5a27c634f9648a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3a5a27c634f9648a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3a5a27c634f9648a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3a5a27c634f9648a)]
    fn rust_3a5a27c634f9648a(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3a5a27c634f9648a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3a5a27c634f9648a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3A5A27C634F9648A,
        GROUP_NAME,
        "count_rust_pattern_3a5a27c634f9648a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3a5a27c634f9648a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3a5a27c634f9648a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3a5a27c634f9648a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3a5a27c634f9648a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3a5a27c634f9648a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3a5a27c634f9648a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3a5a27c634f9648a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3a5a27c634f9648a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3a5a27c634f9648a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3a5a27c634f9648a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3a5a27c634f9648a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3a5a27c634f9648a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3a5a27c634f9648a)]
    fn reference_3a5a27c634f9648a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3a5a27c634f9648a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8419a431675d6566(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8419A431675D6566, GROUP_NAME, "count_rust_s_s_8419a431675d6566")]
    #[bench::empty(args = (0usize), setup = setup_rust_8419a431675d6566)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8419a431675d6566)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8419a431675d6566)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8419a431675d6566)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8419a431675d6566)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8419a431675d6566)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8419a431675d6566)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8419a431675d6566)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8419a431675d6566)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8419a431675d6566)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8419a431675d6566)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8419a431675d6566)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8419a431675d6566)]
    fn rust_8419a431675d6566(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8419a431675d6566"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8419a431675d6566(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8419A431675D6566,
        GROUP_NAME,
        "count_rust_s_s_8419a431675d6566"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8419a431675d6566)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8419a431675d6566)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8419a431675d6566)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8419a431675d6566)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8419a431675d6566)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8419a431675d6566)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8419a431675d6566)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8419a431675d6566)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8419a431675d6566)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8419a431675d6566)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8419a431675d6566)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8419a431675d6566)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8419a431675d6566)]
    fn reference_8419a431675d6566(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8419a431675d6566"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0e20c440f6d21833(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0E20C440F6D21833,
        GROUP_NAME,
        "count_javascript_revert_0e20c440f6d21833"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0e20c440f6d21833)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0e20c440f6d21833)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0e20c440f6d21833)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0e20c440f6d21833)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0e20c440f6d21833)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0e20c440f6d21833)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0e20c440f6d21833)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0e20c440f6d21833)]
    #[bench::space_run(args = (8usize), setup = setup_native_0e20c440f6d21833)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0e20c440f6d21833)]
    #[bench::alternating(args = (10usize), setup = setup_native_0e20c440f6d21833)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0e20c440f6d21833)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0e20c440f6d21833)]
    fn native_0e20c440f6d21833(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0e20c440f6d21833"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0e20c440f6d21833(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0E20C440F6D21833,
        GROUP_NAME,
        "count_rust_revert_0e20c440f6d21833"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0e20c440f6d21833)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0e20c440f6d21833)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0e20c440f6d21833)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0e20c440f6d21833)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0e20c440f6d21833)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0e20c440f6d21833)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0e20c440f6d21833)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0e20c440f6d21833)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0e20c440f6d21833)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0e20c440f6d21833)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0e20c440f6d21833)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0e20c440f6d21833)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0e20c440f6d21833)]
    fn rust_0e20c440f6d21833(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0e20c440f6d21833"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0e20c440f6d21833(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0E20C440F6D21833,
        GROUP_NAME,
        "count_rust_revert_0e20c440f6d21833"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0e20c440f6d21833)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0e20c440f6d21833)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0e20c440f6d21833)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0e20c440f6d21833)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0e20c440f6d21833)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0e20c440f6d21833)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0e20c440f6d21833)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0e20c440f6d21833)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0e20c440f6d21833)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0e20c440f6d21833)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0e20c440f6d21833)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0e20c440f6d21833)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0e20c440f6d21833)]
    fn reference_0e20c440f6d21833(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0e20c440f6d21833"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c8b92398602acd20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C8B92398602ACD20,
        GROUP_NAME,
        "count_javascript_inst_s_c8b92398602acd20"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c8b92398602acd20)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c8b92398602acd20)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c8b92398602acd20)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c8b92398602acd20)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c8b92398602acd20)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c8b92398602acd20)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c8b92398602acd20)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c8b92398602acd20)]
    #[bench::space_run(args = (8usize), setup = setup_native_c8b92398602acd20)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c8b92398602acd20)]
    #[bench::alternating(args = (10usize), setup = setup_native_c8b92398602acd20)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c8b92398602acd20)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c8b92398602acd20)]
    fn native_c8b92398602acd20(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c8b92398602acd20"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c8b92398602acd20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C8B92398602ACD20,
        GROUP_NAME,
        "count_rust_inst_s_c8b92398602acd20"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c8b92398602acd20)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c8b92398602acd20)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c8b92398602acd20)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c8b92398602acd20)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c8b92398602acd20)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c8b92398602acd20)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c8b92398602acd20)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c8b92398602acd20)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c8b92398602acd20)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c8b92398602acd20)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c8b92398602acd20)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c8b92398602acd20)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c8b92398602acd20)]
    fn rust_c8b92398602acd20(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c8b92398602acd20"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c8b92398602acd20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C8B92398602ACD20,
        GROUP_NAME,
        "count_rust_inst_s_c8b92398602acd20"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c8b92398602acd20)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c8b92398602acd20)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c8b92398602acd20)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c8b92398602acd20)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c8b92398602acd20)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c8b92398602acd20)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c8b92398602acd20)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c8b92398602acd20)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c8b92398602acd20)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c8b92398602acd20)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c8b92398602acd20)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c8b92398602acd20)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c8b92398602acd20)]
    fn reference_c8b92398602acd20(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c8b92398602acd20"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f2a5cd7e7c0c3da8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F2A5CD7E7C0C3DA8, GROUP_NAME, "count_rust_git_f2a5cd7e7c0c3da8")]
    #[bench::empty(args = (0usize), setup = setup_rust_f2a5cd7e7c0c3da8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f2a5cd7e7c0c3da8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f2a5cd7e7c0c3da8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f2a5cd7e7c0c3da8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f2a5cd7e7c0c3da8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f2a5cd7e7c0c3da8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f2a5cd7e7c0c3da8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f2a5cd7e7c0c3da8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f2a5cd7e7c0c3da8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f2a5cd7e7c0c3da8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f2a5cd7e7c0c3da8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f2a5cd7e7c0c3da8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f2a5cd7e7c0c3da8)]
    fn rust_f2a5cd7e7c0c3da8(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f2a5cd7e7c0c3da8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f2a5cd7e7c0c3da8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F2A5CD7E7C0C3DA8,
        GROUP_NAME,
        "count_rust_git_f2a5cd7e7c0c3da8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f2a5cd7e7c0c3da8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f2a5cd7e7c0c3da8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f2a5cd7e7c0c3da8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f2a5cd7e7c0c3da8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f2a5cd7e7c0c3da8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f2a5cd7e7c0c3da8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f2a5cd7e7c0c3da8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f2a5cd7e7c0c3da8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f2a5cd7e7c0c3da8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f2a5cd7e7c0c3da8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f2a5cd7e7c0c3da8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f2a5cd7e7c0c3da8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f2a5cd7e7c0c3da8)]
    fn reference_f2a5cd7e7c0c3da8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f2a5cd7e7c0c3da8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_165442c442cc287e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_165442C442CC287E,
        GROUP_NAME,
        "count_rust_builtin_165442c442cc287e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_165442c442cc287e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_165442c442cc287e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_165442c442cc287e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_165442c442cc287e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_165442c442cc287e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_165442c442cc287e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_165442c442cc287e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_165442c442cc287e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_165442c442cc287e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_165442c442cc287e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_165442c442cc287e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_165442c442cc287e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_165442c442cc287e)]
    fn rust_165442c442cc287e(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_165442c442cc287e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_165442c442cc287e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_165442C442CC287E,
        GROUP_NAME,
        "count_rust_builtin_165442c442cc287e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_165442c442cc287e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_165442c442cc287e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_165442c442cc287e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_165442c442cc287e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_165442c442cc287e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_165442c442cc287e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_165442c442cc287e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_165442c442cc287e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_165442c442cc287e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_165442c442cc287e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_165442c442cc287e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_165442c442cc287e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_165442c442cc287e)]
    fn reference_165442c442cc287e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_165442c442cc287e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5be96c32528b2e36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5BE96C32528B2E36,
        GROUP_NAME,
        "count_rust_snapshot_5be96c32528b2e36"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5be96c32528b2e36)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5be96c32528b2e36)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5be96c32528b2e36)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5be96c32528b2e36)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5be96c32528b2e36)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5be96c32528b2e36)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5be96c32528b2e36)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5be96c32528b2e36)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5be96c32528b2e36)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5be96c32528b2e36)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5be96c32528b2e36)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5be96c32528b2e36)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5be96c32528b2e36)]
    fn rust_5be96c32528b2e36(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5be96c32528b2e36"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5be96c32528b2e36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5BE96C32528B2E36,
        GROUP_NAME,
        "count_rust_snapshot_5be96c32528b2e36"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5be96c32528b2e36)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5be96c32528b2e36)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5be96c32528b2e36)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5be96c32528b2e36)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5be96c32528b2e36)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5be96c32528b2e36)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5be96c32528b2e36)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5be96c32528b2e36)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5be96c32528b2e36)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5be96c32528b2e36)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5be96c32528b2e36)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5be96c32528b2e36)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5be96c32528b2e36)]
    fn reference_5be96c32528b2e36(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5be96c32528b2e36"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ae60c06f6ebfc5a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AE60C06F6EBFC5A8,
        GROUP_NAME,
        "count_javascript_pattern_ae60c06f6ebfc5a8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ae60c06f6ebfc5a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ae60c06f6ebfc5a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ae60c06f6ebfc5a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ae60c06f6ebfc5a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ae60c06f6ebfc5a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ae60c06f6ebfc5a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ae60c06f6ebfc5a8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ae60c06f6ebfc5a8)]
    #[bench::space_run(args = (8usize), setup = setup_native_ae60c06f6ebfc5a8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ae60c06f6ebfc5a8)]
    #[bench::alternating(args = (10usize), setup = setup_native_ae60c06f6ebfc5a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ae60c06f6ebfc5a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ae60c06f6ebfc5a8)]
    fn native_ae60c06f6ebfc5a8(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ae60c06f6ebfc5a8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ae60c06f6ebfc5a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AE60C06F6EBFC5A8,
        GROUP_NAME,
        "count_rust_pattern_ae60c06f6ebfc5a8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ae60c06f6ebfc5a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ae60c06f6ebfc5a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ae60c06f6ebfc5a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ae60c06f6ebfc5a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ae60c06f6ebfc5a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ae60c06f6ebfc5a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ae60c06f6ebfc5a8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ae60c06f6ebfc5a8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ae60c06f6ebfc5a8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ae60c06f6ebfc5a8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ae60c06f6ebfc5a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ae60c06f6ebfc5a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ae60c06f6ebfc5a8)]
    fn rust_ae60c06f6ebfc5a8(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ae60c06f6ebfc5a8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ae60c06f6ebfc5a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AE60C06F6EBFC5A8,
        GROUP_NAME,
        "count_rust_pattern_ae60c06f6ebfc5a8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ae60c06f6ebfc5a8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ae60c06f6ebfc5a8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ae60c06f6ebfc5a8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ae60c06f6ebfc5a8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ae60c06f6ebfc5a8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ae60c06f6ebfc5a8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ae60c06f6ebfc5a8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ae60c06f6ebfc5a8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ae60c06f6ebfc5a8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ae60c06f6ebfc5a8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ae60c06f6ebfc5a8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ae60c06f6ebfc5a8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ae60c06f6ebfc5a8)]
    fn reference_ae60c06f6ebfc5a8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ae60c06f6ebfc5a8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5e015dfe104f0619(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5E015DFE104F0619,
        GROUP_NAME,
        "count_javascript_f_d_e_d_5e015dfe104f0619"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5e015dfe104f0619)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5e015dfe104f0619)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5e015dfe104f0619)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5e015dfe104f0619)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5e015dfe104f0619)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5e015dfe104f0619)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5e015dfe104f0619)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5e015dfe104f0619)]
    #[bench::space_run(args = (8usize), setup = setup_native_5e015dfe104f0619)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5e015dfe104f0619)]
    #[bench::alternating(args = (10usize), setup = setup_native_5e015dfe104f0619)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5e015dfe104f0619)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5e015dfe104f0619)]
    fn native_5e015dfe104f0619(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5e015dfe104f0619"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5e015dfe104f0619(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5E015DFE104F0619,
        GROUP_NAME,
        "count_rust_f_d_e_d_5e015dfe104f0619"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5e015dfe104f0619)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5e015dfe104f0619)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5e015dfe104f0619)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5e015dfe104f0619)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5e015dfe104f0619)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5e015dfe104f0619)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5e015dfe104f0619)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5e015dfe104f0619)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5e015dfe104f0619)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5e015dfe104f0619)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5e015dfe104f0619)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5e015dfe104f0619)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5e015dfe104f0619)]
    fn rust_5e015dfe104f0619(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5e015dfe104f0619"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5e015dfe104f0619(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5E015DFE104F0619,
        GROUP_NAME,
        "count_rust_f_d_e_d_5e015dfe104f0619"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5e015dfe104f0619)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5e015dfe104f0619)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5e015dfe104f0619)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5e015dfe104f0619)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5e015dfe104f0619)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5e015dfe104f0619)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5e015dfe104f0619)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5e015dfe104f0619)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5e015dfe104f0619)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5e015dfe104f0619)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5e015dfe104f0619)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5e015dfe104f0619)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5e015dfe104f0619)]
    fn reference_5e015dfe104f0619(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5e015dfe104f0619"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d69fccb4606896ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D69FCCB4606896AE,
        GROUP_NAME,
        "count_javascript_s_s_a_za_d69fccb4606896ae"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d69fccb4606896ae)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d69fccb4606896ae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d69fccb4606896ae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d69fccb4606896ae)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d69fccb4606896ae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d69fccb4606896ae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d69fccb4606896ae)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d69fccb4606896ae)]
    #[bench::space_run(args = (8usize), setup = setup_native_d69fccb4606896ae)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d69fccb4606896ae)]
    #[bench::alternating(args = (10usize), setup = setup_native_d69fccb4606896ae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d69fccb4606896ae)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d69fccb4606896ae)]
    fn native_d69fccb4606896ae(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d69fccb4606896ae"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d69fccb4606896ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D69FCCB4606896AE,
        GROUP_NAME,
        "count_rust_s_s_a_za_d69fccb4606896ae"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d69fccb4606896ae)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d69fccb4606896ae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d69fccb4606896ae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d69fccb4606896ae)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d69fccb4606896ae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d69fccb4606896ae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d69fccb4606896ae)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d69fccb4606896ae)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d69fccb4606896ae)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d69fccb4606896ae)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d69fccb4606896ae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d69fccb4606896ae)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d69fccb4606896ae)]
    fn rust_d69fccb4606896ae(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d69fccb4606896ae"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d69fccb4606896ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D69FCCB4606896AE,
        GROUP_NAME,
        "count_rust_s_s_a_za_d69fccb4606896ae"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d69fccb4606896ae)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d69fccb4606896ae)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d69fccb4606896ae)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d69fccb4606896ae)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d69fccb4606896ae)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d69fccb4606896ae)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d69fccb4606896ae)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d69fccb4606896ae)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d69fccb4606896ae)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d69fccb4606896ae)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d69fccb4606896ae)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d69fccb4606896ae)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d69fccb4606896ae)]
    fn reference_d69fccb4606896ae(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d69fccb4606896ae"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a05a848264ee2469(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A05A848264EE2469,
        GROUP_NAME,
        "count_javascript_pattern_a05a848264ee2469"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a05a848264ee2469)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a05a848264ee2469)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a05a848264ee2469)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a05a848264ee2469)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a05a848264ee2469)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a05a848264ee2469)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a05a848264ee2469)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a05a848264ee2469)]
    #[bench::space_run(args = (8usize), setup = setup_native_a05a848264ee2469)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a05a848264ee2469)]
    #[bench::alternating(args = (10usize), setup = setup_native_a05a848264ee2469)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a05a848264ee2469)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a05a848264ee2469)]
    fn native_a05a848264ee2469(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a05a848264ee2469"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a05a848264ee2469(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A05A848264EE2469,
        GROUP_NAME,
        "count_rust_pattern_a05a848264ee2469"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a05a848264ee2469)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a05a848264ee2469)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a05a848264ee2469)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a05a848264ee2469)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a05a848264ee2469)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a05a848264ee2469)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a05a848264ee2469)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a05a848264ee2469)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a05a848264ee2469)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a05a848264ee2469)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a05a848264ee2469)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a05a848264ee2469)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a05a848264ee2469)]
    fn rust_a05a848264ee2469(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a05a848264ee2469"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a05a848264ee2469(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A05A848264EE2469,
        GROUP_NAME,
        "count_rust_pattern_a05a848264ee2469"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a05a848264ee2469)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a05a848264ee2469)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a05a848264ee2469)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a05a848264ee2469)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a05a848264ee2469)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a05a848264ee2469)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a05a848264ee2469)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a05a848264ee2469)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a05a848264ee2469)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a05a848264ee2469)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a05a848264ee2469)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a05a848264ee2469)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a05a848264ee2469)]
    fn reference_a05a848264ee2469(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a05a848264ee2469"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b1cec10fa8839cd8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B1CEC10FA8839CD8,
        GROUP_NAME,
        "count_javascript_diff_git_a_b_b1cec10fa8839cd8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b1cec10fa8839cd8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b1cec10fa8839cd8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b1cec10fa8839cd8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b1cec10fa8839cd8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b1cec10fa8839cd8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b1cec10fa8839cd8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b1cec10fa8839cd8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b1cec10fa8839cd8)]
    #[bench::space_run(args = (8usize), setup = setup_native_b1cec10fa8839cd8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b1cec10fa8839cd8)]
    #[bench::alternating(args = (10usize), setup = setup_native_b1cec10fa8839cd8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b1cec10fa8839cd8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b1cec10fa8839cd8)]
    fn native_b1cec10fa8839cd8(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b1cec10fa8839cd8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b1cec10fa8839cd8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B1CEC10FA8839CD8,
        GROUP_NAME,
        "count_rust_diff_git_a_b_b1cec10fa8839cd8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b1cec10fa8839cd8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b1cec10fa8839cd8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b1cec10fa8839cd8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b1cec10fa8839cd8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b1cec10fa8839cd8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b1cec10fa8839cd8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b1cec10fa8839cd8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b1cec10fa8839cd8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b1cec10fa8839cd8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b1cec10fa8839cd8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b1cec10fa8839cd8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b1cec10fa8839cd8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b1cec10fa8839cd8)]
    fn rust_b1cec10fa8839cd8(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b1cec10fa8839cd8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b1cec10fa8839cd8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B1CEC10FA8839CD8,
        GROUP_NAME,
        "count_rust_diff_git_a_b_b1cec10fa8839cd8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b1cec10fa8839cd8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b1cec10fa8839cd8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b1cec10fa8839cd8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b1cec10fa8839cd8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b1cec10fa8839cd8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b1cec10fa8839cd8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b1cec10fa8839cd8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b1cec10fa8839cd8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b1cec10fa8839cd8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b1cec10fa8839cd8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b1cec10fa8839cd8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b1cec10fa8839cd8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b1cec10fa8839cd8)]
    fn reference_b1cec10fa8839cd8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b1cec10fa8839cd8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_86be26f07651f11a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_86BE26F07651F11A,
        GROUP_NAME,
        "count_javascript_variable_is_not_declared_86be26f07651f11a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_86be26f07651f11a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_86be26f07651f11a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_86be26f07651f11a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_86be26f07651f11a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_86be26f07651f11a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_86be26f07651f11a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_86be26f07651f11a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_86be26f07651f11a)]
    #[bench::space_run(args = (8usize), setup = setup_native_86be26f07651f11a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_86be26f07651f11a)]
    #[bench::alternating(args = (10usize), setup = setup_native_86be26f07651f11a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_86be26f07651f11a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_86be26f07651f11a)]
    fn native_86be26f07651f11a(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_86be26f07651f11a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_86be26f07651f11a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_86BE26F07651F11A,
        GROUP_NAME,
        "count_rust_variable_is_not_declared_86be26f07651f11a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_86be26f07651f11a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_86be26f07651f11a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_86be26f07651f11a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_86be26f07651f11a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_86be26f07651f11a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_86be26f07651f11a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_86be26f07651f11a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_86be26f07651f11a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_86be26f07651f11a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_86be26f07651f11a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_86be26f07651f11a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_86be26f07651f11a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_86be26f07651f11a)]
    fn rust_86be26f07651f11a(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_86be26f07651f11a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_86be26f07651f11a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_86BE26F07651F11A,
        GROUP_NAME,
        "count_rust_variable_is_not_declared_86be26f07651f11a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_86be26f07651f11a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_86be26f07651f11a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_86be26f07651f11a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_86be26f07651f11a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_86be26f07651f11a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_86be26f07651f11a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_86be26f07651f11a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_86be26f07651f11a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_86be26f07651f11a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_86be26f07651f11a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_86be26f07651f11a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_86be26f07651f11a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_86be26f07651f11a)]
    fn reference_86be26f07651f11a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_86be26f07651f11a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4ba49744e2577f3f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4BA49744E2577F3F,
        GROUP_NAME,
        "count_javascript_yarnpkg_plugin_4ba49744e2577f3f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4ba49744e2577f3f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4ba49744e2577f3f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4ba49744e2577f3f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4ba49744e2577f3f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4ba49744e2577f3f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4ba49744e2577f3f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4ba49744e2577f3f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4ba49744e2577f3f)]
    #[bench::space_run(args = (8usize), setup = setup_native_4ba49744e2577f3f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4ba49744e2577f3f)]
    #[bench::alternating(args = (10usize), setup = setup_native_4ba49744e2577f3f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4ba49744e2577f3f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4ba49744e2577f3f)]
    fn native_4ba49744e2577f3f(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4ba49744e2577f3f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4ba49744e2577f3f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4BA49744E2577F3F,
        GROUP_NAME,
        "count_rust_yarnpkg_plugin_4ba49744e2577f3f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4ba49744e2577f3f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4ba49744e2577f3f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4ba49744e2577f3f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4ba49744e2577f3f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4ba49744e2577f3f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4ba49744e2577f3f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4ba49744e2577f3f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4ba49744e2577f3f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4ba49744e2577f3f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4ba49744e2577f3f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4ba49744e2577f3f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4ba49744e2577f3f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4ba49744e2577f3f)]
    fn rust_4ba49744e2577f3f(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4ba49744e2577f3f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4ba49744e2577f3f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4BA49744E2577F3F,
        GROUP_NAME,
        "count_rust_yarnpkg_plugin_4ba49744e2577f3f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4ba49744e2577f3f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4ba49744e2577f3f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4ba49744e2577f3f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4ba49744e2577f3f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4ba49744e2577f3f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4ba49744e2577f3f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4ba49744e2577f3f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4ba49744e2577f3f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4ba49744e2577f3f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4ba49744e2577f3f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4ba49744e2577f3f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4ba49744e2577f3f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4ba49744e2577f3f)]
    fn reference_4ba49744e2577f3f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4ba49744e2577f3f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_68aa3c6da9aa78a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_68AA3C6DA9AA78A8,
        GROUP_NAME,
        "count_javascript_n_68aa3c6da9aa78a8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_68aa3c6da9aa78a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_68aa3c6da9aa78a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_68aa3c6da9aa78a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_68aa3c6da9aa78a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_68aa3c6da9aa78a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_68aa3c6da9aa78a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_68aa3c6da9aa78a8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_68aa3c6da9aa78a8)]
    #[bench::space_run(args = (8usize), setup = setup_native_68aa3c6da9aa78a8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_68aa3c6da9aa78a8)]
    #[bench::alternating(args = (10usize), setup = setup_native_68aa3c6da9aa78a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_68aa3c6da9aa78a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_68aa3c6da9aa78a8)]
    fn native_68aa3c6da9aa78a8(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_68aa3c6da9aa78a8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_68aa3c6da9aa78a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_68AA3C6DA9AA78A8, GROUP_NAME, "count_rust_n_68aa3c6da9aa78a8")]
    #[bench::empty(args = (0usize), setup = setup_rust_68aa3c6da9aa78a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_68aa3c6da9aa78a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_68aa3c6da9aa78a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_68aa3c6da9aa78a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_68aa3c6da9aa78a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_68aa3c6da9aa78a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_68aa3c6da9aa78a8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_68aa3c6da9aa78a8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_68aa3c6da9aa78a8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_68aa3c6da9aa78a8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_68aa3c6da9aa78a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_68aa3c6da9aa78a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_68aa3c6da9aa78a8)]
    fn rust_68aa3c6da9aa78a8(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_68aa3c6da9aa78a8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_68aa3c6da9aa78a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_68AA3C6DA9AA78A8,
        GROUP_NAME,
        "count_rust_n_68aa3c6da9aa78a8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_68aa3c6da9aa78a8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_68aa3c6da9aa78a8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_68aa3c6da9aa78a8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_68aa3c6da9aa78a8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_68aa3c6da9aa78a8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_68aa3c6da9aa78a8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_68aa3c6da9aa78a8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_68aa3c6da9aa78a8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_68aa3c6da9aa78a8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_68aa3c6da9aa78a8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_68aa3c6da9aa78a8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_68aa3c6da9aa78a8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_68aa3c6da9aa78a8)]
    fn reference_68aa3c6da9aa78a8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_68aa3c6da9aa78a8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_121b98a2f5ebbca1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_121B98A2F5EBBCA1,
        GROUP_NAME,
        "count_javascript_gi_121b98a2f5ebbca1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_121b98a2f5ebbca1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_121b98a2f5ebbca1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_121b98a2f5ebbca1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_121b98a2f5ebbca1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_121b98a2f5ebbca1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_121b98a2f5ebbca1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_121b98a2f5ebbca1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_121b98a2f5ebbca1)]
    #[bench::space_run(args = (8usize), setup = setup_native_121b98a2f5ebbca1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_121b98a2f5ebbca1)]
    #[bench::alternating(args = (10usize), setup = setup_native_121b98a2f5ebbca1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_121b98a2f5ebbca1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_121b98a2f5ebbca1)]
    fn native_121b98a2f5ebbca1(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_121b98a2f5ebbca1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_121b98a2f5ebbca1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_121B98A2F5EBBCA1, GROUP_NAME, "count_rust_gi_121b98a2f5ebbca1")]
    #[bench::empty(args = (0usize), setup = setup_rust_121b98a2f5ebbca1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_121b98a2f5ebbca1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_121b98a2f5ebbca1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_121b98a2f5ebbca1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_121b98a2f5ebbca1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_121b98a2f5ebbca1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_121b98a2f5ebbca1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_121b98a2f5ebbca1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_121b98a2f5ebbca1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_121b98a2f5ebbca1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_121b98a2f5ebbca1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_121b98a2f5ebbca1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_121b98a2f5ebbca1)]
    fn rust_121b98a2f5ebbca1(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_121b98a2f5ebbca1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_121b98a2f5ebbca1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_121B98A2F5EBBCA1,
        GROUP_NAME,
        "count_rust_gi_121b98a2f5ebbca1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_121b98a2f5ebbca1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_121b98a2f5ebbca1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_121b98a2f5ebbca1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_121b98a2f5ebbca1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_121b98a2f5ebbca1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_121b98a2f5ebbca1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_121b98a2f5ebbca1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_121b98a2f5ebbca1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_121b98a2f5ebbca1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_121b98a2f5ebbca1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_121b98a2f5ebbca1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_121b98a2f5ebbca1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_121b98a2f5ebbca1)]
    fn reference_121b98a2f5ebbca1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_121b98a2f5ebbca1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_67bacb91cf408078(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_67BACB91CF408078,
        GROUP_NAME,
        "count_javascript_igm_67bacb91cf408078"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_67bacb91cf408078)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_67bacb91cf408078)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_67bacb91cf408078)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_67bacb91cf408078)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_67bacb91cf408078)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_67bacb91cf408078)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_67bacb91cf408078)]
    #[bench::zero_run(args = (7usize), setup = setup_native_67bacb91cf408078)]
    #[bench::space_run(args = (8usize), setup = setup_native_67bacb91cf408078)]
    #[bench::newline_run(args = (9usize), setup = setup_native_67bacb91cf408078)]
    #[bench::alternating(args = (10usize), setup = setup_native_67bacb91cf408078)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_67bacb91cf408078)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_67bacb91cf408078)]
    fn native_67bacb91cf408078(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_67bacb91cf408078"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_67bacb91cf408078(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_67BACB91CF408078, GROUP_NAME, "count_rust_igm_67bacb91cf408078")]
    #[bench::empty(args = (0usize), setup = setup_rust_67bacb91cf408078)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_67bacb91cf408078)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_67bacb91cf408078)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_67bacb91cf408078)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_67bacb91cf408078)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_67bacb91cf408078)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_67bacb91cf408078)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_67bacb91cf408078)]
    #[bench::space_run(args = (8usize), setup = setup_rust_67bacb91cf408078)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_67bacb91cf408078)]
    #[bench::alternating(args = (10usize), setup = setup_rust_67bacb91cf408078)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_67bacb91cf408078)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_67bacb91cf408078)]
    fn rust_67bacb91cf408078(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_67bacb91cf408078"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_67bacb91cf408078(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_67BACB91CF408078,
        GROUP_NAME,
        "count_rust_igm_67bacb91cf408078"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_67bacb91cf408078)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_67bacb91cf408078)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_67bacb91cf408078)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_67bacb91cf408078)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_67bacb91cf408078)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_67bacb91cf408078)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_67bacb91cf408078)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_67bacb91cf408078)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_67bacb91cf408078)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_67bacb91cf408078)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_67bacb91cf408078)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_67bacb91cf408078)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_67bacb91cf408078)]
    fn reference_67bacb91cf408078(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_67bacb91cf408078"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a8362317965631df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A8362317965631DF,
        GROUP_NAME,
        "count_javascript_yugi_a8362317965631df"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a8362317965631df)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a8362317965631df)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a8362317965631df)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a8362317965631df)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a8362317965631df)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a8362317965631df)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a8362317965631df)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a8362317965631df)]
    #[bench::space_run(args = (8usize), setup = setup_native_a8362317965631df)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a8362317965631df)]
    #[bench::alternating(args = (10usize), setup = setup_native_a8362317965631df)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a8362317965631df)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a8362317965631df)]
    fn native_a8362317965631df(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a8362317965631df"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a8362317965631df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A8362317965631DF, GROUP_NAME, "count_rust_yugi_a8362317965631df")]
    #[bench::empty(args = (0usize), setup = setup_rust_a8362317965631df)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a8362317965631df)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a8362317965631df)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a8362317965631df)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a8362317965631df)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a8362317965631df)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a8362317965631df)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a8362317965631df)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a8362317965631df)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a8362317965631df)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a8362317965631df)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a8362317965631df)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a8362317965631df)]
    fn rust_a8362317965631df(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a8362317965631df"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a8362317965631df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A8362317965631DF,
        GROUP_NAME,
        "count_rust_yugi_a8362317965631df"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a8362317965631df)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a8362317965631df)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a8362317965631df)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a8362317965631df)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a8362317965631df)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a8362317965631df)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a8362317965631df)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a8362317965631df)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a8362317965631df)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a8362317965631df)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a8362317965631df)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a8362317965631df)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a8362317965631df)]
    fn reference_a8362317965631df(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a8362317965631df"
        );
        std::hint::black_box(result)
    }
    fn setup_native_acbb5bd103838aff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ACBB5BD103838AFF,
        GROUP_NAME,
        "count_javascript_a_z_acbb5bd103838aff"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_acbb5bd103838aff)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_acbb5bd103838aff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_acbb5bd103838aff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_acbb5bd103838aff)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_acbb5bd103838aff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_acbb5bd103838aff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_acbb5bd103838aff)]
    #[bench::zero_run(args = (7usize), setup = setup_native_acbb5bd103838aff)]
    #[bench::space_run(args = (8usize), setup = setup_native_acbb5bd103838aff)]
    #[bench::newline_run(args = (9usize), setup = setup_native_acbb5bd103838aff)]
    #[bench::alternating(args = (10usize), setup = setup_native_acbb5bd103838aff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_acbb5bd103838aff)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_acbb5bd103838aff)]
    fn native_acbb5bd103838aff(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_acbb5bd103838aff"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_acbb5bd103838aff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_ACBB5BD103838AFF, GROUP_NAME, "count_rust_a_z_acbb5bd103838aff")]
    #[bench::empty(args = (0usize), setup = setup_rust_acbb5bd103838aff)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_acbb5bd103838aff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_acbb5bd103838aff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_acbb5bd103838aff)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_acbb5bd103838aff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_acbb5bd103838aff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_acbb5bd103838aff)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_acbb5bd103838aff)]
    #[bench::space_run(args = (8usize), setup = setup_rust_acbb5bd103838aff)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_acbb5bd103838aff)]
    #[bench::alternating(args = (10usize), setup = setup_rust_acbb5bd103838aff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_acbb5bd103838aff)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_acbb5bd103838aff)]
    fn rust_acbb5bd103838aff(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_acbb5bd103838aff"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_acbb5bd103838aff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ACBB5BD103838AFF,
        GROUP_NAME,
        "count_rust_a_z_acbb5bd103838aff"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_acbb5bd103838aff)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_acbb5bd103838aff)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_acbb5bd103838aff)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_acbb5bd103838aff)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_acbb5bd103838aff)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_acbb5bd103838aff)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_acbb5bd103838aff)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_acbb5bd103838aff)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_acbb5bd103838aff)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_acbb5bd103838aff)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_acbb5bd103838aff)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_acbb5bd103838aff)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_acbb5bd103838aff)]
    fn reference_acbb5bd103838aff(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_acbb5bd103838aff"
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
                criterion::BenchmarkId::new(RUST_AD9421F7C4ADDFD8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ad9421f7c4addfd8(regime);
                    bencher.iter(|| rust_ad9421f7c4addfd8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AD9421F7C4ADDFD8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ad9421f7c4addfd8(regime);
                    bencher.iter(|| reference_ad9421f7c4addfd8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AF993F3B003709A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_af993f3b003709a8(regime);
                    bencher.iter(|| native_af993f3b003709a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AF993F3B003709A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_af993f3b003709a8(regime);
                    bencher.iter(|| rust_af993f3b003709a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AF993F3B003709A8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_af993f3b003709a8(regime);
                    bencher.iter(|| reference_af993f3b003709a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C983DA5632CF0D89.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c983da5632cf0d89(regime);
                    bencher.iter(|| native_c983da5632cf0d89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C983DA5632CF0D89.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c983da5632cf0d89(regime);
                    bencher.iter(|| rust_c983da5632cf0d89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C983DA5632CF0D89.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c983da5632cf0d89(regime);
                    bencher.iter(|| reference_c983da5632cf0d89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D2555AC6648F14B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d2555ac6648f14b0(regime);
                    bencher.iter(|| native_d2555ac6648f14b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D2555AC6648F14B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d2555ac6648f14b0(regime);
                    bencher.iter(|| rust_d2555ac6648f14b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D2555AC6648F14B0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d2555ac6648f14b0(regime);
                    bencher.iter(|| reference_d2555ac6648f14b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_48A814266A64405C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_48a814266a64405c(regime);
                    bencher.iter(|| native_48a814266a64405c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_48A814266A64405C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_48a814266a64405c(regime);
                    bencher.iter(|| rust_48a814266a64405c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_48A814266A64405C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_48a814266a64405c(regime);
                    bencher.iter(|| reference_48a814266a64405c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FB6BCB398BCADBB6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fb6bcb398bcadbb6(regime);
                    bencher.iter(|| native_fb6bcb398bcadbb6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FB6BCB398BCADBB6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fb6bcb398bcadbb6(regime);
                    bencher.iter(|| rust_fb6bcb398bcadbb6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FB6BCB398BCADBB6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fb6bcb398bcadbb6(regime);
                    bencher.iter(|| reference_fb6bcb398bcadbb6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BEA0804E92591AA2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bea0804e92591aa2(regime);
                    bencher.iter(|| rust_bea0804e92591aa2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BEA0804E92591AA2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bea0804e92591aa2(regime);
                    bencher.iter(|| reference_bea0804e92591aa2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_60880626B28D1067.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_60880626b28d1067(regime);
                    bencher.iter(|| rust_60880626b28d1067(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_60880626B28D1067.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_60880626b28d1067(regime);
                    bencher.iter(|| reference_60880626b28d1067(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A82469A6BBF18D01.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a82469a6bbf18d01(regime);
                    bencher.iter(|| native_a82469a6bbf18d01(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A82469A6BBF18D01.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a82469a6bbf18d01(regime);
                    bencher.iter(|| rust_a82469a6bbf18d01(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A82469A6BBF18D01.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a82469a6bbf18d01(regime);
                    bencher.iter(|| reference_a82469a6bbf18d01(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2924D1D844673FFB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2924d1d844673ffb(regime);
                    bencher.iter(|| rust_2924d1d844673ffb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2924D1D844673FFB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2924d1d844673ffb(regime);
                    bencher.iter(|| reference_2924d1d844673ffb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BE4FD5B9F6FC8DA7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_be4fd5b9f6fc8da7(regime);
                    bencher.iter(|| rust_be4fd5b9f6fc8da7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BE4FD5B9F6FC8DA7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_be4fd5b9f6fc8da7(regime);
                    bencher.iter(|| reference_be4fd5b9f6fc8da7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DE1B8249551246D5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_de1b8249551246d5(regime);
                    bencher.iter(|| native_de1b8249551246d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DE1B8249551246D5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_de1b8249551246d5(regime);
                    bencher.iter(|| rust_de1b8249551246d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DE1B8249551246D5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_de1b8249551246d5(regime);
                    bencher.iter(|| reference_de1b8249551246d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E6BA14AC94B37388.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e6ba14ac94b37388(regime);
                    bencher.iter(|| native_e6ba14ac94b37388(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E6BA14AC94B37388.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e6ba14ac94b37388(regime);
                    bencher.iter(|| rust_e6ba14ac94b37388(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E6BA14AC94B37388.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e6ba14ac94b37388(regime);
                    bencher.iter(|| reference_e6ba14ac94b37388(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3A5A27C634F9648A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3a5a27c634f9648a(regime);
                    bencher.iter(|| native_3a5a27c634f9648a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3A5A27C634F9648A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3a5a27c634f9648a(regime);
                    bencher.iter(|| rust_3a5a27c634f9648a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3A5A27C634F9648A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3a5a27c634f9648a(regime);
                    bencher.iter(|| reference_3a5a27c634f9648a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8419A431675D6566.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8419a431675d6566(regime);
                    bencher.iter(|| rust_8419a431675d6566(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8419A431675D6566.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8419a431675d6566(regime);
                    bencher.iter(|| reference_8419a431675d6566(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0E20C440F6D21833.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0e20c440f6d21833(regime);
                    bencher.iter(|| native_0e20c440f6d21833(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0E20C440F6D21833.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0e20c440f6d21833(regime);
                    bencher.iter(|| rust_0e20c440f6d21833(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0E20C440F6D21833.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0e20c440f6d21833(regime);
                    bencher.iter(|| reference_0e20c440f6d21833(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C8B92398602ACD20.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c8b92398602acd20(regime);
                    bencher.iter(|| native_c8b92398602acd20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C8B92398602ACD20.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c8b92398602acd20(regime);
                    bencher.iter(|| rust_c8b92398602acd20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C8B92398602ACD20.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c8b92398602acd20(regime);
                    bencher.iter(|| reference_c8b92398602acd20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F2A5CD7E7C0C3DA8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f2a5cd7e7c0c3da8(regime);
                    bencher.iter(|| rust_f2a5cd7e7c0c3da8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F2A5CD7E7C0C3DA8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f2a5cd7e7c0c3da8(regime);
                    bencher.iter(|| reference_f2a5cd7e7c0c3da8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_165442C442CC287E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_165442c442cc287e(regime);
                    bencher.iter(|| rust_165442c442cc287e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_165442C442CC287E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_165442c442cc287e(regime);
                    bencher.iter(|| reference_165442c442cc287e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5BE96C32528B2E36.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5be96c32528b2e36(regime);
                    bencher.iter(|| rust_5be96c32528b2e36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5BE96C32528B2E36.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5be96c32528b2e36(regime);
                    bencher.iter(|| reference_5be96c32528b2e36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AE60C06F6EBFC5A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ae60c06f6ebfc5a8(regime);
                    bencher.iter(|| native_ae60c06f6ebfc5a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AE60C06F6EBFC5A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ae60c06f6ebfc5a8(regime);
                    bencher.iter(|| rust_ae60c06f6ebfc5a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AE60C06F6EBFC5A8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ae60c06f6ebfc5a8(regime);
                    bencher.iter(|| reference_ae60c06f6ebfc5a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5E015DFE104F0619.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5e015dfe104f0619(regime);
                    bencher.iter(|| native_5e015dfe104f0619(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5E015DFE104F0619.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5e015dfe104f0619(regime);
                    bencher.iter(|| rust_5e015dfe104f0619(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5E015DFE104F0619.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5e015dfe104f0619(regime);
                    bencher.iter(|| reference_5e015dfe104f0619(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D69FCCB4606896AE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d69fccb4606896ae(regime);
                    bencher.iter(|| native_d69fccb4606896ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D69FCCB4606896AE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d69fccb4606896ae(regime);
                    bencher.iter(|| rust_d69fccb4606896ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D69FCCB4606896AE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d69fccb4606896ae(regime);
                    bencher.iter(|| reference_d69fccb4606896ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A05A848264EE2469.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a05a848264ee2469(regime);
                    bencher.iter(|| native_a05a848264ee2469(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A05A848264EE2469.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a05a848264ee2469(regime);
                    bencher.iter(|| rust_a05a848264ee2469(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A05A848264EE2469.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a05a848264ee2469(regime);
                    bencher.iter(|| reference_a05a848264ee2469(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B1CEC10FA8839CD8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b1cec10fa8839cd8(regime);
                    bencher.iter(|| native_b1cec10fa8839cd8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B1CEC10FA8839CD8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b1cec10fa8839cd8(regime);
                    bencher.iter(|| rust_b1cec10fa8839cd8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B1CEC10FA8839CD8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b1cec10fa8839cd8(regime);
                    bencher.iter(|| reference_b1cec10fa8839cd8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_86BE26F07651F11A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_86be26f07651f11a(regime);
                    bencher.iter(|| native_86be26f07651f11a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_86BE26F07651F11A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_86be26f07651f11a(regime);
                    bencher.iter(|| rust_86be26f07651f11a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_86BE26F07651F11A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_86be26f07651f11a(regime);
                    bencher.iter(|| reference_86be26f07651f11a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4BA49744E2577F3F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4ba49744e2577f3f(regime);
                    bencher.iter(|| native_4ba49744e2577f3f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4BA49744E2577F3F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4ba49744e2577f3f(regime);
                    bencher.iter(|| rust_4ba49744e2577f3f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4BA49744E2577F3F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4ba49744e2577f3f(regime);
                    bencher.iter(|| reference_4ba49744e2577f3f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_68AA3C6DA9AA78A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_68aa3c6da9aa78a8(regime);
                    bencher.iter(|| native_68aa3c6da9aa78a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_68AA3C6DA9AA78A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_68aa3c6da9aa78a8(regime);
                    bencher.iter(|| rust_68aa3c6da9aa78a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_68AA3C6DA9AA78A8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_68aa3c6da9aa78a8(regime);
                    bencher.iter(|| reference_68aa3c6da9aa78a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_121B98A2F5EBBCA1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_121b98a2f5ebbca1(regime);
                    bencher.iter(|| native_121b98a2f5ebbca1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_121B98A2F5EBBCA1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_121b98a2f5ebbca1(regime);
                    bencher.iter(|| rust_121b98a2f5ebbca1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_121B98A2F5EBBCA1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_121b98a2f5ebbca1(regime);
                    bencher.iter(|| reference_121b98a2f5ebbca1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_67BACB91CF408078.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_67bacb91cf408078(regime);
                    bencher.iter(|| native_67bacb91cf408078(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_67BACB91CF408078.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_67bacb91cf408078(regime);
                    bencher.iter(|| rust_67bacb91cf408078(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_67BACB91CF408078.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_67bacb91cf408078(regime);
                    bencher.iter(|| reference_67bacb91cf408078(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A8362317965631DF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a8362317965631df(regime);
                    bencher.iter(|| native_a8362317965631df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A8362317965631DF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a8362317965631df(regime);
                    bencher.iter(|| rust_a8362317965631df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A8362317965631DF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a8362317965631df(regime);
                    bencher.iter(|| reference_a8362317965631df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ACBB5BD103838AFF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_acbb5bd103838aff(regime);
                    bencher.iter(|| native_acbb5bd103838aff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ACBB5BD103838AFF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_acbb5bd103838aff(regime);
                    bencher.iter(|| rust_acbb5bd103838aff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ACBB5BD103838AFF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_acbb5bd103838aff(regime);
                    bencher.iter(|| reference_acbb5bd103838aff(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_AD9421F7C4ADDFD8 , REFERENCE_AD9421F7C4ADDFD8 , NATIVE_AF993F3B003709A8 , RUST_AF993F3B003709A8 , REFERENCE_AF993F3B003709A8 , NATIVE_C983DA5632CF0D89 , RUST_C983DA5632CF0D89 , REFERENCE_C983DA5632CF0D89 , NATIVE_D2555AC6648F14B0 , RUST_D2555AC6648F14B0 , REFERENCE_D2555AC6648F14B0 , NATIVE_48A814266A64405C , RUST_48A814266A64405C , REFERENCE_48A814266A64405C , NATIVE_FB6BCB398BCADBB6 , RUST_FB6BCB398BCADBB6 , REFERENCE_FB6BCB398BCADBB6 , RUST_BEA0804E92591AA2 , REFERENCE_BEA0804E92591AA2 , RUST_60880626B28D1067 , REFERENCE_60880626B28D1067 , NATIVE_A82469A6BBF18D01 , RUST_A82469A6BBF18D01 , REFERENCE_A82469A6BBF18D01 , RUST_2924D1D844673FFB , REFERENCE_2924D1D844673FFB , RUST_BE4FD5B9F6FC8DA7 , REFERENCE_BE4FD5B9F6FC8DA7 , NATIVE_DE1B8249551246D5 , RUST_DE1B8249551246D5 , REFERENCE_DE1B8249551246D5 , NATIVE_E6BA14AC94B37388 , RUST_E6BA14AC94B37388 , REFERENCE_E6BA14AC94B37388 , NATIVE_3A5A27C634F9648A , RUST_3A5A27C634F9648A , REFERENCE_3A5A27C634F9648A , RUST_8419A431675D6566 , REFERENCE_8419A431675D6566 , NATIVE_0E20C440F6D21833 , RUST_0E20C440F6D21833 , REFERENCE_0E20C440F6D21833 , NATIVE_C8B92398602ACD20 , RUST_C8B92398602ACD20 , REFERENCE_C8B92398602ACD20 , RUST_F2A5CD7E7C0C3DA8 , REFERENCE_F2A5CD7E7C0C3DA8 , RUST_165442C442CC287E , REFERENCE_165442C442CC287E , RUST_5BE96C32528B2E36 , REFERENCE_5BE96C32528B2E36 , NATIVE_AE60C06F6EBFC5A8 , RUST_AE60C06F6EBFC5A8 , REFERENCE_AE60C06F6EBFC5A8 , NATIVE_5E015DFE104F0619 , RUST_5E015DFE104F0619 , REFERENCE_5E015DFE104F0619 , NATIVE_D69FCCB4606896AE , RUST_D69FCCB4606896AE , REFERENCE_D69FCCB4606896AE , NATIVE_A05A848264EE2469 , RUST_A05A848264EE2469 , REFERENCE_A05A848264EE2469 , NATIVE_B1CEC10FA8839CD8 , RUST_B1CEC10FA8839CD8 , REFERENCE_B1CEC10FA8839CD8 , NATIVE_86BE26F07651F11A , RUST_86BE26F07651F11A , REFERENCE_86BE26F07651F11A , NATIVE_4BA49744E2577F3F , RUST_4BA49744E2577F3F , REFERENCE_4BA49744E2577F3F , NATIVE_68AA3C6DA9AA78A8 , RUST_68AA3C6DA9AA78A8 , REFERENCE_68AA3C6DA9AA78A8 , NATIVE_121B98A2F5EBBCA1 , RUST_121B98A2F5EBBCA1 , REFERENCE_121B98A2F5EBBCA1 , NATIVE_67BACB91CF408078 , RUST_67BACB91CF408078 , REFERENCE_67BACB91CF408078 , NATIVE_A8362317965631DF , RUST_A8362317965631DF , REFERENCE_A8362317965631DF , NATIVE_ACBB5BD103838AFF , RUST_ACBB5BD103838AFF , REFERENCE_ACBB5BD103838AFF] , } , } ,);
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
