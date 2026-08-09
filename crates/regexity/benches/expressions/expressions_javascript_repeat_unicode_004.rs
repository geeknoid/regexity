//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_repeat_unicode_004";
regexity::regex!(Native0, "r(\\d+)", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "r(\\d+)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "\\/devtools\\/page\\/([^/]+)",
    dialect = JavaScript
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "\\/devtools\\/page\\/([^/]+)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "boundary=(\\S+)", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "boundary=(\\S+)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "other=([^&]+)", dialect = JavaScript);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "other=([^&]+)", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "applewebkit\\/(\\d+)", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "applewebkit\\/(\\d+)", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "build=([^&]+)", dialect = JavaScript);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "build=([^&]+)", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "alias-(\\w+)[\\s]*:(.*)", dialect = JavaScript);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "alias-(\\w+)[\\s]*:(.*)", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "exports\\.(\\w+)\\s*=", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "exports\\.(\\w+)\\s*=", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "\\$(\\d+)(i|s)?", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "\\$(\\d+)(i|s)?", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "(?:r)\\$(\\d+)(i)?", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "(?:r)\\$(\\d+)(i)?", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "\\[([^\\]]+)\\]\\((\\.[^\\)]+)\\)",
    dialect = JavaScript
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "\\[([^\\]]+)\\]\\((\\.[^\\)]+)\\)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "dev\\.(\\d+)\\.(\\d+)", dialect = JavaScript);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "dev\\.(\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, ":(\\d+):(\\d+)", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, ":(\\d+):(\\d+)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "@(?<scope>[^/]+)\\/(?<slug>[^/]+)",
    dialect = JavaScript
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "@(?<scope>[^/]+)\\/(?<slug>[^/]+)", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "Recrawled this watch (\\d+) times, most recently because:\\n([^:]+)",
    dialect = JavaScript
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "Recrawled this watch (\\d+) times, most recently because:\\n([^:]+)",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "<length>\\{(\\d+),(\\d+)\\}",
    dialect = JavaScript
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "<length>\\{(\\d+),(\\d+)\\}", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "locator\\(([^)]+),hasnottext=([^),]+)\\)",
    dialect = JavaScript
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "locator\\(([^)]+),hasnottext=([^),]+)\\)",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "\\[example:([\\w\\_]+) ([\\w\\:\\/\\.\\-\\_ \\s]+)\\]",
    dialect = JavaScript
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "\\[example:([\\w\\_]+) ([\\w\\:\\/\\.\\-\\_ \\s]+)\\]",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "\\[link:([\\w:/.\\-_()?#=!~]+) ([\\w\\p{L}:/.\\-_'\\s]+)\\]",
    dialect = JavaScript
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "\\[link:([\\w:/.\\-_()?#=!~]+) ([\\w\\p{L}:/.\\-_'\\s]+)\\]",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "\\((\\d+),(\\d+)\\)", dialect = JavaScript);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "\\((\\d+),(\\d+)\\)", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "\\,set([\\w]+)\\(([^)]+)\\)",
    dialect = JavaScript
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "\\,set([\\w]+)\\(([^)]+)\\)", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "locator\\(([^)]+),hastext=([^),]+)\\)",
    dialect = JavaScript
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "locator\\(([^)]+),hastext=([^),]+)\\)",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "\\[(.+)\\]\\((.*?)\\)", dialect = JavaScript);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "\\[(.+)\\]\\((.*?)\\)", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "@([\\w-]+)\\/(.*)", dialect = JavaScript);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "@([\\w-]+)\\/(.*)", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "<!-- GEN:([^ ]+) -->([^<]*)<!-- GEN:stop -->",
    dialect = JavaScript
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "<!-- GEN:([^ ]+) -->([^<]*)<!-- GEN:stop -->",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "\\[(\\d+)\\]", dialect = JavaScript);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "\\[(\\d+)\\]", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "ReadonlyArray<\\?(?<type>\\w+)>",
    dialect = JavaScript
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "ReadonlyArray<\\?(?<type>\\w+)>", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "\\{(?<hexDigits>[\\dA-F]+)\\}",
    dialect = JavaScript
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "\\{(?<hexDigits>[\\dA-F]+)\\}", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "__VITE_ASSET__([\\w$]+)__", dialect = JavaScript);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "__VITE_ASSET__([\\w$]+)__", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "\\((\\d+)\\)", dialect = JavaScript);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "\\((\\d+)\\)", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "screen\\(([^)]+)\\)", dialect = JavaScript);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "screen\\(([^)]+)\\)", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "<NextMarker>([^<]+)<\\/NextMarker>",
    dialect = JavaScript
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "<NextMarker>([^<]+)<\\/NextMarker>", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 13683usize,
        id: "77407f20dcdf510f",
        pattern: "r(\\d+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/utils/bisect-chromium.mjs",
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
        index: 6883usize,
        id: "7f782d4181897fa6",
        pattern: "\\/devtools\\/page\\/([^/]+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright-core/src/server/webkit/webview/wvBrowser.ts",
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
        index: 13120usize,
        id: "7fe75796419036db",
        pattern: "boundary=(\\S+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright-core/src/server/harBackend.ts",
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
        index: 13617usize,
        id: "939e4f9aa6b36a4c",
        pattern: "other=([^&]+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/lodash/lodash/blob/a666ba591064c8011988275790ad7d625279f09c/perf/asset/perf-ui.js",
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
        index: 13071usize,
        id: "bea2f2fce6caff68",
        pattern: "applewebkit\\/(\\d+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/socketio/socket.io/blob/ae7fb46e08c5ed964b4a1ea8b1703e816511598e/packages/socket.io/client-dist/socket.io.js",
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
        index: 13123usize,
        id: "beca670ad5902772",
        pattern: "build=([^&]+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/lodash/lodash/blob/a666ba591064c8011988275790ad7d625279f09c/perf/asset/perf-ui.js",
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
        index: 13057usize,
        id: "a18bae1879900363",
        pattern: "alias-(\\w+)[\\s]*:(.*)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/utils/doclint/api_parser.js",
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
        index: 13261usize,
        id: "f585b45245e4403b",
        pattern: "exports\\.(\\w+)\\s*=",
        engine: "ECMAScript RegExp",
        url: "https://github.com/rollup/rollup/blob/34b8b924c815ec9413d7821f6fd54cc615584a51/scripts/lint-native-js.js",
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
        index: 6260usize,
        id: "6fb84fe0d71acd9d",
        pattern: "\\$(\\d+)(i|s)?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/locatorParser.ts",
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
        index: 1110usize,
        id: "6bbf4443c81ff35e",
        pattern: "(?:r)\\$(\\d+)(i)?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/locatorParser.ts",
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
        index: 7357usize,
        id: "c6d87a628ebf1a3e",
        pattern: "\\[([^\\]]+)\\]\\((\\.[^\\)]+)\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/utils/doclint/linkUtils.js",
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
        index: 13209usize,
        id: "3fc249d09b6eb614",
        pattern: "dev\\.(\\d+)\\.(\\d+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/TypeScript/blob/5739027c9a7df24e27123f453a50c011b37717b6/Herebyfile.mjs",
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
        index: 3718usize,
        id: "6571c636772a9df9",
        pattern: ":(\\d+):(\\d+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/core/errors/dev/utils.ts",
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
        index: 4529usize,
        id: "7bed8006703ee9a3",
        pattern: "@(?<scope>[^/]+)\\/(?<slug>[^/]+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/releasing/commands/src/publish/publishPackedPkg.ts",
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
        index: 5113usize,
        id: "b12ab32f0a0ba078",
        pattern: "Recrawled this watch (\\d+) times, most recently because:\\n([^:]+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/jest-haste-map/src/watchers/WatchmanWatcher.js",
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
        index: 4408usize,
        id: "1cf136f2071f7cc9",
        pattern: "<length>\\{(\\d+),(\\d+)\\}",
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
        index: 13526usize,
        id: "1d2eb701e0c413dd",
        pattern: "locator\\(([^)]+),hasnottext=([^),]+)\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/locatorParser.ts",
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
        index: 7439usize,
        id: "8a435c76fc59d704",
        pattern: "\\[example:([\\w\\_]+) ([\\w\\:\\/\\.\\-\\_ \\s]+)\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/manual/resources/lesson.js",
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
        index: 7445usize,
        id: "c485dd9fb3018e0e",
        pattern: "\\[link:([\\w:/.\\-_()?#=!~]+) ([\\w\\p{L}:/.\\-_'\\s]+)\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/manual/resources/lesson.js",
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
        index: 6396usize,
        id: "cdd4b4b8f04d1bc0",
        pattern: "\\((\\d+),(\\d+)\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/vscode-zipfs/sources/TerminalLinkProvider.ts",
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
        index: 6581usize,
        id: "cf825a573e65e146",
        pattern: "\\,set([\\w]+)\\(([^)]+)\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/locatorParser.ts",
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
        index: 13527usize,
        id: "ef792e8885fcee22",
        pattern: "locator\\(([^)]+),hastext=([^),]+)\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/locatorParser.ts",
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
        index: 7324usize,
        id: "d21b02eff92ac278",
        pattern: "\\[(.+)\\]\\((.*?)\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/utils/doclint/cli.js",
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
        index: 4531usize,
        id: "00d1bf00dc6d2df7",
        pattern: "@([\\w-]+)\\/(.*)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/utils/check_deps.js",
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
        index: 4199usize,
        id: "24a8e878622e31dc",
        pattern: "<!-- GEN:([^ ]+) -->([^<]*)<!-- GEN:stop -->",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/utils/doclint/cli.js",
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
        index: 7365usize,
        id: "0716e1e2872c514b",
        pattern: "\\[(\\d+)\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/utils/markdown.js",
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
        index: 5112usize,
        id: "0aba3df3b8356dc3",
        pattern: "ReadonlyArray<\\?(?<type>\\w+)>",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/scripts/generate-flow-estree-type-definition.js",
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
        index: 8455usize,
        id: "0b37ec34e4e3b2c9",
        pattern: "\\{(?<hexDigits>[\\dA-F]+)\\}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/utils/char-source.js",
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
        index: 13003usize,
        id: "0d99fe9668e598d9",
        pattern: "__VITE_ASSET__([\\w$]+)__",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/asset.ts",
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
        index: 6398usize,
        id: "1b383e0fcc912724",
        pattern: "\\((\\d+)\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/vscode-zipfs/sources/TerminalLinkProvider.ts",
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
        index: 13721usize,
        id: "1cd6785c8f4721bf",
        pattern: "screen\\(([^)]+)\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-upgrade/src/codemods/css/migrate-media-screen.ts",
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
        index: 4296usize,
        id: "20da90b1f4613e2c",
        pattern: "<NextMarker>([^<]+)<\\/NextMarker>",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/utils/bisect-chromium.mjs",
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
    fn setup_native_77407f20dcdf510f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_77407F20DCDF510F,
        GROUP_NAME,
        "count_javascript_r_d_77407f20dcdf510f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_77407f20dcdf510f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_77407f20dcdf510f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_77407f20dcdf510f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_77407f20dcdf510f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_77407f20dcdf510f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_77407f20dcdf510f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_77407f20dcdf510f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_77407f20dcdf510f)]
    #[bench::space_run(args = (8usize), setup = setup_native_77407f20dcdf510f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_77407f20dcdf510f)]
    #[bench::alternating(args = (10usize), setup = setup_native_77407f20dcdf510f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_77407f20dcdf510f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_77407f20dcdf510f)]
    fn native_77407f20dcdf510f(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_77407f20dcdf510f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_77407f20dcdf510f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_77407F20DCDF510F, GROUP_NAME, "count_rust_r_d_77407f20dcdf510f")]
    #[bench::empty(args = (0usize), setup = setup_rust_77407f20dcdf510f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_77407f20dcdf510f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_77407f20dcdf510f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_77407f20dcdf510f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_77407f20dcdf510f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_77407f20dcdf510f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_77407f20dcdf510f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_77407f20dcdf510f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_77407f20dcdf510f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_77407f20dcdf510f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_77407f20dcdf510f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_77407f20dcdf510f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_77407f20dcdf510f)]
    fn rust_77407f20dcdf510f(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_77407f20dcdf510f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_77407f20dcdf510f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_77407F20DCDF510F,
        GROUP_NAME,
        "count_rust_r_d_77407f20dcdf510f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_77407f20dcdf510f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_77407f20dcdf510f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_77407f20dcdf510f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_77407f20dcdf510f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_77407f20dcdf510f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_77407f20dcdf510f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_77407f20dcdf510f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_77407f20dcdf510f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_77407f20dcdf510f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_77407f20dcdf510f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_77407f20dcdf510f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_77407f20dcdf510f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_77407f20dcdf510f)]
    fn reference_77407f20dcdf510f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_77407f20dcdf510f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7f782d4181897fa6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7F782D4181897FA6,
        GROUP_NAME,
        "count_rust_devtools_page_7f782d4181897fa6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7f782d4181897fa6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7f782d4181897fa6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7f782d4181897fa6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7f782d4181897fa6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7f782d4181897fa6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7f782d4181897fa6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7f782d4181897fa6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7f782d4181897fa6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7f782d4181897fa6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7f782d4181897fa6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7f782d4181897fa6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7f782d4181897fa6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7f782d4181897fa6)]
    fn rust_7f782d4181897fa6(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7f782d4181897fa6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7f782d4181897fa6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7F782D4181897FA6,
        GROUP_NAME,
        "count_rust_devtools_page_7f782d4181897fa6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7f782d4181897fa6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7f782d4181897fa6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7f782d4181897fa6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7f782d4181897fa6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7f782d4181897fa6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7f782d4181897fa6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7f782d4181897fa6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7f782d4181897fa6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7f782d4181897fa6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7f782d4181897fa6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7f782d4181897fa6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7f782d4181897fa6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7f782d4181897fa6)]
    fn reference_7f782d4181897fa6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7f782d4181897fa6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7fe75796419036db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7FE75796419036DB,
        GROUP_NAME,
        "count_javascript_boundary_s_7fe75796419036db"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7fe75796419036db)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7fe75796419036db)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7fe75796419036db)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7fe75796419036db)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7fe75796419036db)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7fe75796419036db)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7fe75796419036db)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7fe75796419036db)]
    #[bench::space_run(args = (8usize), setup = setup_native_7fe75796419036db)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7fe75796419036db)]
    #[bench::alternating(args = (10usize), setup = setup_native_7fe75796419036db)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7fe75796419036db)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7fe75796419036db)]
    fn native_7fe75796419036db(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7fe75796419036db"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7fe75796419036db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7FE75796419036DB,
        GROUP_NAME,
        "count_rust_boundary_s_7fe75796419036db"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7fe75796419036db)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7fe75796419036db)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7fe75796419036db)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7fe75796419036db)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7fe75796419036db)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7fe75796419036db)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7fe75796419036db)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7fe75796419036db)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7fe75796419036db)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7fe75796419036db)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7fe75796419036db)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7fe75796419036db)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7fe75796419036db)]
    fn rust_7fe75796419036db(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7fe75796419036db"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7fe75796419036db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7FE75796419036DB,
        GROUP_NAME,
        "count_rust_boundary_s_7fe75796419036db"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7fe75796419036db)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7fe75796419036db)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7fe75796419036db)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7fe75796419036db)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7fe75796419036db)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7fe75796419036db)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7fe75796419036db)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7fe75796419036db)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7fe75796419036db)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7fe75796419036db)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7fe75796419036db)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7fe75796419036db)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7fe75796419036db)]
    fn reference_7fe75796419036db(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7fe75796419036db"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_939e4f9aa6b36a4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_939E4F9AA6B36A4C, GROUP_NAME, "count_rust_other_939e4f9aa6b36a4c")]
    #[bench::empty(args = (0usize), setup = setup_rust_939e4f9aa6b36a4c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_939e4f9aa6b36a4c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_939e4f9aa6b36a4c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_939e4f9aa6b36a4c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_939e4f9aa6b36a4c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_939e4f9aa6b36a4c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_939e4f9aa6b36a4c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_939e4f9aa6b36a4c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_939e4f9aa6b36a4c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_939e4f9aa6b36a4c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_939e4f9aa6b36a4c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_939e4f9aa6b36a4c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_939e4f9aa6b36a4c)]
    fn rust_939e4f9aa6b36a4c(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_939e4f9aa6b36a4c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_939e4f9aa6b36a4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_939E4F9AA6B36A4C,
        GROUP_NAME,
        "count_rust_other_939e4f9aa6b36a4c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_939e4f9aa6b36a4c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_939e4f9aa6b36a4c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_939e4f9aa6b36a4c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_939e4f9aa6b36a4c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_939e4f9aa6b36a4c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_939e4f9aa6b36a4c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_939e4f9aa6b36a4c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_939e4f9aa6b36a4c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_939e4f9aa6b36a4c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_939e4f9aa6b36a4c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_939e4f9aa6b36a4c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_939e4f9aa6b36a4c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_939e4f9aa6b36a4c)]
    fn reference_939e4f9aa6b36a4c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_939e4f9aa6b36a4c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bea2f2fce6caff68(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BEA2F2FCE6CAFF68,
        GROUP_NAME,
        "count_javascript_applewebkit_d_bea2f2fce6caff68"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bea2f2fce6caff68)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bea2f2fce6caff68)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bea2f2fce6caff68)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bea2f2fce6caff68)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bea2f2fce6caff68)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bea2f2fce6caff68)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bea2f2fce6caff68)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bea2f2fce6caff68)]
    #[bench::space_run(args = (8usize), setup = setup_native_bea2f2fce6caff68)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bea2f2fce6caff68)]
    #[bench::alternating(args = (10usize), setup = setup_native_bea2f2fce6caff68)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bea2f2fce6caff68)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bea2f2fce6caff68)]
    fn native_bea2f2fce6caff68(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bea2f2fce6caff68"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bea2f2fce6caff68(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BEA2F2FCE6CAFF68,
        GROUP_NAME,
        "count_rust_applewebkit_d_bea2f2fce6caff68"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bea2f2fce6caff68)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bea2f2fce6caff68)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bea2f2fce6caff68)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bea2f2fce6caff68)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bea2f2fce6caff68)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bea2f2fce6caff68)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bea2f2fce6caff68)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bea2f2fce6caff68)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bea2f2fce6caff68)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bea2f2fce6caff68)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bea2f2fce6caff68)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bea2f2fce6caff68)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bea2f2fce6caff68)]
    fn rust_bea2f2fce6caff68(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bea2f2fce6caff68"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bea2f2fce6caff68(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BEA2F2FCE6CAFF68,
        GROUP_NAME,
        "count_rust_applewebkit_d_bea2f2fce6caff68"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bea2f2fce6caff68)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bea2f2fce6caff68)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bea2f2fce6caff68)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bea2f2fce6caff68)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bea2f2fce6caff68)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bea2f2fce6caff68)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bea2f2fce6caff68)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bea2f2fce6caff68)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bea2f2fce6caff68)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bea2f2fce6caff68)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bea2f2fce6caff68)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bea2f2fce6caff68)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bea2f2fce6caff68)]
    fn reference_bea2f2fce6caff68(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bea2f2fce6caff68"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_beca670ad5902772(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_BECA670AD5902772, GROUP_NAME, "count_rust_build_beca670ad5902772")]
    #[bench::empty(args = (0usize), setup = setup_rust_beca670ad5902772)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_beca670ad5902772)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_beca670ad5902772)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_beca670ad5902772)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_beca670ad5902772)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_beca670ad5902772)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_beca670ad5902772)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_beca670ad5902772)]
    #[bench::space_run(args = (8usize), setup = setup_rust_beca670ad5902772)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_beca670ad5902772)]
    #[bench::alternating(args = (10usize), setup = setup_rust_beca670ad5902772)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_beca670ad5902772)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_beca670ad5902772)]
    fn rust_beca670ad5902772(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_beca670ad5902772"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_beca670ad5902772(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BECA670AD5902772,
        GROUP_NAME,
        "count_rust_build_beca670ad5902772"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_beca670ad5902772)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_beca670ad5902772)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_beca670ad5902772)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_beca670ad5902772)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_beca670ad5902772)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_beca670ad5902772)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_beca670ad5902772)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_beca670ad5902772)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_beca670ad5902772)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_beca670ad5902772)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_beca670ad5902772)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_beca670ad5902772)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_beca670ad5902772)]
    fn reference_beca670ad5902772(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_beca670ad5902772"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a18bae1879900363(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A18BAE1879900363,
        GROUP_NAME,
        "count_javascript_alias_w_s_a18bae1879900363"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a18bae1879900363)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a18bae1879900363)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a18bae1879900363)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a18bae1879900363)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a18bae1879900363)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a18bae1879900363)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a18bae1879900363)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a18bae1879900363)]
    #[bench::space_run(args = (8usize), setup = setup_native_a18bae1879900363)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a18bae1879900363)]
    #[bench::alternating(args = (10usize), setup = setup_native_a18bae1879900363)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a18bae1879900363)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a18bae1879900363)]
    fn native_a18bae1879900363(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a18bae1879900363"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a18bae1879900363(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A18BAE1879900363,
        GROUP_NAME,
        "count_rust_alias_w_s_a18bae1879900363"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a18bae1879900363)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a18bae1879900363)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a18bae1879900363)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a18bae1879900363)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a18bae1879900363)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a18bae1879900363)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a18bae1879900363)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a18bae1879900363)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a18bae1879900363)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a18bae1879900363)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a18bae1879900363)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a18bae1879900363)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a18bae1879900363)]
    fn rust_a18bae1879900363(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a18bae1879900363"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a18bae1879900363(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A18BAE1879900363,
        GROUP_NAME,
        "count_rust_alias_w_s_a18bae1879900363"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a18bae1879900363)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a18bae1879900363)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a18bae1879900363)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a18bae1879900363)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a18bae1879900363)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a18bae1879900363)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a18bae1879900363)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a18bae1879900363)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a18bae1879900363)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a18bae1879900363)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a18bae1879900363)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a18bae1879900363)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a18bae1879900363)]
    fn reference_a18bae1879900363(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a18bae1879900363"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f585b45245e4403b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F585B45245E4403B,
        GROUP_NAME,
        "count_javascript_exports_w_s_f585b45245e4403b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f585b45245e4403b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f585b45245e4403b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f585b45245e4403b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f585b45245e4403b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f585b45245e4403b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f585b45245e4403b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f585b45245e4403b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f585b45245e4403b)]
    #[bench::space_run(args = (8usize), setup = setup_native_f585b45245e4403b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f585b45245e4403b)]
    #[bench::alternating(args = (10usize), setup = setup_native_f585b45245e4403b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f585b45245e4403b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f585b45245e4403b)]
    fn native_f585b45245e4403b(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f585b45245e4403b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f585b45245e4403b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F585B45245E4403B,
        GROUP_NAME,
        "count_rust_exports_w_s_f585b45245e4403b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f585b45245e4403b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f585b45245e4403b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f585b45245e4403b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f585b45245e4403b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f585b45245e4403b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f585b45245e4403b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f585b45245e4403b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f585b45245e4403b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f585b45245e4403b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f585b45245e4403b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f585b45245e4403b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f585b45245e4403b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f585b45245e4403b)]
    fn rust_f585b45245e4403b(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f585b45245e4403b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f585b45245e4403b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F585B45245E4403B,
        GROUP_NAME,
        "count_rust_exports_w_s_f585b45245e4403b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f585b45245e4403b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f585b45245e4403b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f585b45245e4403b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f585b45245e4403b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f585b45245e4403b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f585b45245e4403b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f585b45245e4403b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f585b45245e4403b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f585b45245e4403b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f585b45245e4403b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f585b45245e4403b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f585b45245e4403b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f585b45245e4403b)]
    fn reference_f585b45245e4403b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f585b45245e4403b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6fb84fe0d71acd9d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6FB84FE0D71ACD9D,
        GROUP_NAME,
        "count_javascript_d_i_s_6fb84fe0d71acd9d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6fb84fe0d71acd9d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6fb84fe0d71acd9d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6fb84fe0d71acd9d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6fb84fe0d71acd9d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6fb84fe0d71acd9d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6fb84fe0d71acd9d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6fb84fe0d71acd9d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6fb84fe0d71acd9d)]
    #[bench::space_run(args = (8usize), setup = setup_native_6fb84fe0d71acd9d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6fb84fe0d71acd9d)]
    #[bench::alternating(args = (10usize), setup = setup_native_6fb84fe0d71acd9d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6fb84fe0d71acd9d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6fb84fe0d71acd9d)]
    fn native_6fb84fe0d71acd9d(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6fb84fe0d71acd9d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6fb84fe0d71acd9d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6FB84FE0D71ACD9D, GROUP_NAME, "count_rust_d_i_s_6fb84fe0d71acd9d")]
    #[bench::empty(args = (0usize), setup = setup_rust_6fb84fe0d71acd9d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6fb84fe0d71acd9d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6fb84fe0d71acd9d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6fb84fe0d71acd9d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6fb84fe0d71acd9d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6fb84fe0d71acd9d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6fb84fe0d71acd9d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6fb84fe0d71acd9d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6fb84fe0d71acd9d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6fb84fe0d71acd9d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6fb84fe0d71acd9d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6fb84fe0d71acd9d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6fb84fe0d71acd9d)]
    fn rust_6fb84fe0d71acd9d(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6fb84fe0d71acd9d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6fb84fe0d71acd9d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6FB84FE0D71ACD9D,
        GROUP_NAME,
        "count_rust_d_i_s_6fb84fe0d71acd9d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6fb84fe0d71acd9d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6fb84fe0d71acd9d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6fb84fe0d71acd9d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6fb84fe0d71acd9d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6fb84fe0d71acd9d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6fb84fe0d71acd9d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6fb84fe0d71acd9d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6fb84fe0d71acd9d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6fb84fe0d71acd9d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6fb84fe0d71acd9d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6fb84fe0d71acd9d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6fb84fe0d71acd9d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6fb84fe0d71acd9d)]
    fn reference_6fb84fe0d71acd9d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6fb84fe0d71acd9d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6bbf4443c81ff35e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6BBF4443C81FF35E,
        GROUP_NAME,
        "count_javascript_r_d_i_6bbf4443c81ff35e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6bbf4443c81ff35e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6bbf4443c81ff35e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6bbf4443c81ff35e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6bbf4443c81ff35e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6bbf4443c81ff35e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6bbf4443c81ff35e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6bbf4443c81ff35e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6bbf4443c81ff35e)]
    #[bench::space_run(args = (8usize), setup = setup_native_6bbf4443c81ff35e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6bbf4443c81ff35e)]
    #[bench::alternating(args = (10usize), setup = setup_native_6bbf4443c81ff35e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6bbf4443c81ff35e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6bbf4443c81ff35e)]
    fn native_6bbf4443c81ff35e(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6bbf4443c81ff35e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6bbf4443c81ff35e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6BBF4443C81FF35E, GROUP_NAME, "count_rust_r_d_i_6bbf4443c81ff35e")]
    #[bench::empty(args = (0usize), setup = setup_rust_6bbf4443c81ff35e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6bbf4443c81ff35e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6bbf4443c81ff35e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6bbf4443c81ff35e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6bbf4443c81ff35e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6bbf4443c81ff35e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6bbf4443c81ff35e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6bbf4443c81ff35e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6bbf4443c81ff35e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6bbf4443c81ff35e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6bbf4443c81ff35e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6bbf4443c81ff35e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6bbf4443c81ff35e)]
    fn rust_6bbf4443c81ff35e(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6bbf4443c81ff35e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6bbf4443c81ff35e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6BBF4443C81FF35E,
        GROUP_NAME,
        "count_rust_r_d_i_6bbf4443c81ff35e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6bbf4443c81ff35e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6bbf4443c81ff35e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6bbf4443c81ff35e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6bbf4443c81ff35e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6bbf4443c81ff35e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6bbf4443c81ff35e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6bbf4443c81ff35e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6bbf4443c81ff35e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6bbf4443c81ff35e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6bbf4443c81ff35e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6bbf4443c81ff35e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6bbf4443c81ff35e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6bbf4443c81ff35e)]
    fn reference_6bbf4443c81ff35e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6bbf4443c81ff35e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c6d87a628ebf1a3e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C6D87A628EBF1A3E,
        GROUP_NAME,
        "count_rust_pattern_c6d87a628ebf1a3e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c6d87a628ebf1a3e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c6d87a628ebf1a3e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c6d87a628ebf1a3e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c6d87a628ebf1a3e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c6d87a628ebf1a3e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c6d87a628ebf1a3e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c6d87a628ebf1a3e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c6d87a628ebf1a3e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c6d87a628ebf1a3e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c6d87a628ebf1a3e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c6d87a628ebf1a3e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c6d87a628ebf1a3e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c6d87a628ebf1a3e)]
    fn rust_c6d87a628ebf1a3e(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c6d87a628ebf1a3e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c6d87a628ebf1a3e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C6D87A628EBF1A3E,
        GROUP_NAME,
        "count_rust_pattern_c6d87a628ebf1a3e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c6d87a628ebf1a3e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c6d87a628ebf1a3e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c6d87a628ebf1a3e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c6d87a628ebf1a3e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c6d87a628ebf1a3e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c6d87a628ebf1a3e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c6d87a628ebf1a3e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c6d87a628ebf1a3e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c6d87a628ebf1a3e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c6d87a628ebf1a3e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c6d87a628ebf1a3e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c6d87a628ebf1a3e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c6d87a628ebf1a3e)]
    fn reference_c6d87a628ebf1a3e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c6d87a628ebf1a3e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3fc249d09b6eb614(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3FC249D09B6EB614,
        GROUP_NAME,
        "count_javascript_dev_d_d_3fc249d09b6eb614"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3fc249d09b6eb614)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3fc249d09b6eb614)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3fc249d09b6eb614)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3fc249d09b6eb614)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3fc249d09b6eb614)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3fc249d09b6eb614)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3fc249d09b6eb614)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3fc249d09b6eb614)]
    #[bench::space_run(args = (8usize), setup = setup_native_3fc249d09b6eb614)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3fc249d09b6eb614)]
    #[bench::alternating(args = (10usize), setup = setup_native_3fc249d09b6eb614)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3fc249d09b6eb614)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3fc249d09b6eb614)]
    fn native_3fc249d09b6eb614(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3fc249d09b6eb614"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3fc249d09b6eb614(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3FC249D09B6EB614,
        GROUP_NAME,
        "count_rust_dev_d_d_3fc249d09b6eb614"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3fc249d09b6eb614)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3fc249d09b6eb614)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3fc249d09b6eb614)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3fc249d09b6eb614)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3fc249d09b6eb614)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3fc249d09b6eb614)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3fc249d09b6eb614)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3fc249d09b6eb614)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3fc249d09b6eb614)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3fc249d09b6eb614)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3fc249d09b6eb614)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3fc249d09b6eb614)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3fc249d09b6eb614)]
    fn rust_3fc249d09b6eb614(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3fc249d09b6eb614"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3fc249d09b6eb614(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3FC249D09B6EB614,
        GROUP_NAME,
        "count_rust_dev_d_d_3fc249d09b6eb614"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3fc249d09b6eb614)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3fc249d09b6eb614)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3fc249d09b6eb614)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3fc249d09b6eb614)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3fc249d09b6eb614)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3fc249d09b6eb614)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3fc249d09b6eb614)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3fc249d09b6eb614)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3fc249d09b6eb614)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3fc249d09b6eb614)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3fc249d09b6eb614)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3fc249d09b6eb614)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3fc249d09b6eb614)]
    fn reference_3fc249d09b6eb614(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3fc249d09b6eb614"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6571c636772a9df9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6571C636772A9DF9,
        GROUP_NAME,
        "count_javascript_d_d_6571c636772a9df9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6571c636772a9df9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6571c636772a9df9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6571c636772a9df9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6571c636772a9df9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6571c636772a9df9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6571c636772a9df9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6571c636772a9df9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6571c636772a9df9)]
    #[bench::space_run(args = (8usize), setup = setup_native_6571c636772a9df9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6571c636772a9df9)]
    #[bench::alternating(args = (10usize), setup = setup_native_6571c636772a9df9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6571c636772a9df9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6571c636772a9df9)]
    fn native_6571c636772a9df9(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6571c636772a9df9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6571c636772a9df9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6571C636772A9DF9, GROUP_NAME, "count_rust_d_d_6571c636772a9df9")]
    #[bench::empty(args = (0usize), setup = setup_rust_6571c636772a9df9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6571c636772a9df9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6571c636772a9df9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6571c636772a9df9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6571c636772a9df9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6571c636772a9df9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6571c636772a9df9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6571c636772a9df9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6571c636772a9df9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6571c636772a9df9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6571c636772a9df9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6571c636772a9df9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6571c636772a9df9)]
    fn rust_6571c636772a9df9(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6571c636772a9df9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6571c636772a9df9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6571C636772A9DF9,
        GROUP_NAME,
        "count_rust_d_d_6571c636772a9df9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6571c636772a9df9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6571c636772a9df9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6571c636772a9df9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6571c636772a9df9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6571c636772a9df9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6571c636772a9df9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6571c636772a9df9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6571c636772a9df9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6571c636772a9df9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6571c636772a9df9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6571c636772a9df9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6571c636772a9df9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6571c636772a9df9)]
    fn reference_6571c636772a9df9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6571c636772a9df9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7bed8006703ee9a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7BED8006703EE9A3,
        GROUP_NAME,
        "count_javascript_scope_slug_7bed8006703ee9a3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7bed8006703ee9a3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7bed8006703ee9a3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7bed8006703ee9a3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7bed8006703ee9a3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7bed8006703ee9a3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7bed8006703ee9a3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7bed8006703ee9a3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7bed8006703ee9a3)]
    #[bench::space_run(args = (8usize), setup = setup_native_7bed8006703ee9a3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7bed8006703ee9a3)]
    #[bench::alternating(args = (10usize), setup = setup_native_7bed8006703ee9a3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7bed8006703ee9a3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7bed8006703ee9a3)]
    fn native_7bed8006703ee9a3(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7bed8006703ee9a3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7bed8006703ee9a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7BED8006703EE9A3,
        GROUP_NAME,
        "count_rust_scope_slug_7bed8006703ee9a3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7bed8006703ee9a3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7bed8006703ee9a3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7bed8006703ee9a3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7bed8006703ee9a3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7bed8006703ee9a3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7bed8006703ee9a3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7bed8006703ee9a3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7bed8006703ee9a3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7bed8006703ee9a3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7bed8006703ee9a3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7bed8006703ee9a3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7bed8006703ee9a3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7bed8006703ee9a3)]
    fn rust_7bed8006703ee9a3(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7bed8006703ee9a3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7bed8006703ee9a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7BED8006703EE9A3,
        GROUP_NAME,
        "count_rust_scope_slug_7bed8006703ee9a3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7bed8006703ee9a3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7bed8006703ee9a3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7bed8006703ee9a3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7bed8006703ee9a3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7bed8006703ee9a3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7bed8006703ee9a3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7bed8006703ee9a3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7bed8006703ee9a3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7bed8006703ee9a3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7bed8006703ee9a3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7bed8006703ee9a3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7bed8006703ee9a3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7bed8006703ee9a3)]
    fn reference_7bed8006703ee9a3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7bed8006703ee9a3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b12ab32f0a0ba078(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B12AB32F0A0BA078,
        GROUP_NAME,
        "count_javascript_recrawled_this_watch_d_b12ab32f0a0ba078"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b12ab32f0a0ba078)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b12ab32f0a0ba078)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b12ab32f0a0ba078)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b12ab32f0a0ba078)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b12ab32f0a0ba078)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b12ab32f0a0ba078)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b12ab32f0a0ba078)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b12ab32f0a0ba078)]
    #[bench::space_run(args = (8usize), setup = setup_native_b12ab32f0a0ba078)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b12ab32f0a0ba078)]
    #[bench::alternating(args = (10usize), setup = setup_native_b12ab32f0a0ba078)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b12ab32f0a0ba078)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b12ab32f0a0ba078)]
    fn native_b12ab32f0a0ba078(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b12ab32f0a0ba078"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b12ab32f0a0ba078(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B12AB32F0A0BA078,
        GROUP_NAME,
        "count_rust_recrawled_this_watch_d_b12ab32f0a0ba078"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b12ab32f0a0ba078)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b12ab32f0a0ba078)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b12ab32f0a0ba078)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b12ab32f0a0ba078)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b12ab32f0a0ba078)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b12ab32f0a0ba078)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b12ab32f0a0ba078)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b12ab32f0a0ba078)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b12ab32f0a0ba078)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b12ab32f0a0ba078)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b12ab32f0a0ba078)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b12ab32f0a0ba078)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b12ab32f0a0ba078)]
    fn rust_b12ab32f0a0ba078(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b12ab32f0a0ba078"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b12ab32f0a0ba078(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B12AB32F0A0BA078,
        GROUP_NAME,
        "count_rust_recrawled_this_watch_d_b12ab32f0a0ba078"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b12ab32f0a0ba078)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b12ab32f0a0ba078)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b12ab32f0a0ba078)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b12ab32f0a0ba078)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b12ab32f0a0ba078)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b12ab32f0a0ba078)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b12ab32f0a0ba078)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b12ab32f0a0ba078)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b12ab32f0a0ba078)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b12ab32f0a0ba078)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b12ab32f0a0ba078)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b12ab32f0a0ba078)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b12ab32f0a0ba078)]
    fn reference_b12ab32f0a0ba078(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b12ab32f0a0ba078"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1cf136f2071f7cc9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1CF136F2071F7CC9,
        GROUP_NAME,
        "count_javascript_length_d_d_1cf136f2071f7cc9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1cf136f2071f7cc9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1cf136f2071f7cc9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1cf136f2071f7cc9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1cf136f2071f7cc9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1cf136f2071f7cc9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1cf136f2071f7cc9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1cf136f2071f7cc9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1cf136f2071f7cc9)]
    #[bench::space_run(args = (8usize), setup = setup_native_1cf136f2071f7cc9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1cf136f2071f7cc9)]
    #[bench::alternating(args = (10usize), setup = setup_native_1cf136f2071f7cc9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1cf136f2071f7cc9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1cf136f2071f7cc9)]
    fn native_1cf136f2071f7cc9(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1cf136f2071f7cc9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1cf136f2071f7cc9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1CF136F2071F7CC9,
        GROUP_NAME,
        "count_rust_length_d_d_1cf136f2071f7cc9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1cf136f2071f7cc9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1cf136f2071f7cc9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1cf136f2071f7cc9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1cf136f2071f7cc9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1cf136f2071f7cc9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1cf136f2071f7cc9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1cf136f2071f7cc9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1cf136f2071f7cc9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1cf136f2071f7cc9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1cf136f2071f7cc9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1cf136f2071f7cc9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1cf136f2071f7cc9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1cf136f2071f7cc9)]
    fn rust_1cf136f2071f7cc9(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1cf136f2071f7cc9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1cf136f2071f7cc9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1CF136F2071F7CC9,
        GROUP_NAME,
        "count_rust_length_d_d_1cf136f2071f7cc9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1cf136f2071f7cc9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1cf136f2071f7cc9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1cf136f2071f7cc9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1cf136f2071f7cc9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1cf136f2071f7cc9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1cf136f2071f7cc9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1cf136f2071f7cc9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1cf136f2071f7cc9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1cf136f2071f7cc9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1cf136f2071f7cc9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1cf136f2071f7cc9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1cf136f2071f7cc9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1cf136f2071f7cc9)]
    fn reference_1cf136f2071f7cc9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1cf136f2071f7cc9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1d2eb701e0c413dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1D2EB701E0C413DD,
        GROUP_NAME,
        "count_rust_locator_hasnottext_1d2eb701e0c413dd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1d2eb701e0c413dd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1d2eb701e0c413dd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1d2eb701e0c413dd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1d2eb701e0c413dd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1d2eb701e0c413dd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1d2eb701e0c413dd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1d2eb701e0c413dd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1d2eb701e0c413dd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1d2eb701e0c413dd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1d2eb701e0c413dd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1d2eb701e0c413dd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1d2eb701e0c413dd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1d2eb701e0c413dd)]
    fn rust_1d2eb701e0c413dd(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1d2eb701e0c413dd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1d2eb701e0c413dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1D2EB701E0C413DD,
        GROUP_NAME,
        "count_rust_locator_hasnottext_1d2eb701e0c413dd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1d2eb701e0c413dd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1d2eb701e0c413dd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1d2eb701e0c413dd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1d2eb701e0c413dd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1d2eb701e0c413dd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1d2eb701e0c413dd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1d2eb701e0c413dd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1d2eb701e0c413dd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1d2eb701e0c413dd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1d2eb701e0c413dd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1d2eb701e0c413dd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1d2eb701e0c413dd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1d2eb701e0c413dd)]
    fn reference_1d2eb701e0c413dd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1d2eb701e0c413dd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8a435c76fc59d704(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8A435C76FC59D704,
        GROUP_NAME,
        "count_javascript_example_w_w_s_8a435c76fc59d704"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8a435c76fc59d704)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8a435c76fc59d704)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8a435c76fc59d704)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8a435c76fc59d704)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8a435c76fc59d704)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8a435c76fc59d704)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8a435c76fc59d704)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8a435c76fc59d704)]
    #[bench::space_run(args = (8usize), setup = setup_native_8a435c76fc59d704)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8a435c76fc59d704)]
    #[bench::alternating(args = (10usize), setup = setup_native_8a435c76fc59d704)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8a435c76fc59d704)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8a435c76fc59d704)]
    fn native_8a435c76fc59d704(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8a435c76fc59d704"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8a435c76fc59d704(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8A435C76FC59D704,
        GROUP_NAME,
        "count_rust_example_w_w_s_8a435c76fc59d704"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8a435c76fc59d704)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8a435c76fc59d704)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8a435c76fc59d704)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8a435c76fc59d704)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8a435c76fc59d704)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8a435c76fc59d704)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8a435c76fc59d704)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8a435c76fc59d704)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8a435c76fc59d704)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8a435c76fc59d704)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8a435c76fc59d704)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8a435c76fc59d704)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8a435c76fc59d704)]
    fn rust_8a435c76fc59d704(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8a435c76fc59d704"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8a435c76fc59d704(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8A435C76FC59D704,
        GROUP_NAME,
        "count_rust_example_w_w_s_8a435c76fc59d704"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8a435c76fc59d704)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8a435c76fc59d704)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8a435c76fc59d704)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8a435c76fc59d704)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8a435c76fc59d704)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8a435c76fc59d704)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8a435c76fc59d704)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8a435c76fc59d704)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8a435c76fc59d704)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8a435c76fc59d704)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8a435c76fc59d704)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8a435c76fc59d704)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8a435c76fc59d704)]
    fn reference_8a435c76fc59d704(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8a435c76fc59d704"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c485dd9fb3018e0e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C485DD9FB3018E0E,
        GROUP_NAME,
        "count_javascript_link_w_w_p_c485dd9fb3018e0e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c485dd9fb3018e0e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c485dd9fb3018e0e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c485dd9fb3018e0e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c485dd9fb3018e0e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c485dd9fb3018e0e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c485dd9fb3018e0e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c485dd9fb3018e0e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c485dd9fb3018e0e)]
    #[bench::space_run(args = (8usize), setup = setup_native_c485dd9fb3018e0e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c485dd9fb3018e0e)]
    #[bench::alternating(args = (10usize), setup = setup_native_c485dd9fb3018e0e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c485dd9fb3018e0e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c485dd9fb3018e0e)]
    fn native_c485dd9fb3018e0e(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c485dd9fb3018e0e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c485dd9fb3018e0e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C485DD9FB3018E0E,
        GROUP_NAME,
        "count_rust_link_w_w_p_c485dd9fb3018e0e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c485dd9fb3018e0e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c485dd9fb3018e0e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c485dd9fb3018e0e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c485dd9fb3018e0e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c485dd9fb3018e0e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c485dd9fb3018e0e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c485dd9fb3018e0e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c485dd9fb3018e0e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c485dd9fb3018e0e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c485dd9fb3018e0e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c485dd9fb3018e0e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c485dd9fb3018e0e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c485dd9fb3018e0e)]
    fn rust_c485dd9fb3018e0e(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c485dd9fb3018e0e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c485dd9fb3018e0e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C485DD9FB3018E0E,
        GROUP_NAME,
        "count_rust_link_w_w_p_c485dd9fb3018e0e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c485dd9fb3018e0e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c485dd9fb3018e0e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c485dd9fb3018e0e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c485dd9fb3018e0e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c485dd9fb3018e0e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c485dd9fb3018e0e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c485dd9fb3018e0e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c485dd9fb3018e0e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c485dd9fb3018e0e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c485dd9fb3018e0e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c485dd9fb3018e0e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c485dd9fb3018e0e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c485dd9fb3018e0e)]
    fn reference_c485dd9fb3018e0e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c485dd9fb3018e0e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cdd4b4b8f04d1bc0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CDD4B4B8F04D1BC0,
        GROUP_NAME,
        "count_javascript_d_d_cdd4b4b8f04d1bc0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cdd4b4b8f04d1bc0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cdd4b4b8f04d1bc0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cdd4b4b8f04d1bc0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cdd4b4b8f04d1bc0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cdd4b4b8f04d1bc0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cdd4b4b8f04d1bc0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cdd4b4b8f04d1bc0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cdd4b4b8f04d1bc0)]
    #[bench::space_run(args = (8usize), setup = setup_native_cdd4b4b8f04d1bc0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cdd4b4b8f04d1bc0)]
    #[bench::alternating(args = (10usize), setup = setup_native_cdd4b4b8f04d1bc0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cdd4b4b8f04d1bc0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cdd4b4b8f04d1bc0)]
    fn native_cdd4b4b8f04d1bc0(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cdd4b4b8f04d1bc0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cdd4b4b8f04d1bc0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_CDD4B4B8F04D1BC0, GROUP_NAME, "count_rust_d_d_cdd4b4b8f04d1bc0")]
    #[bench::empty(args = (0usize), setup = setup_rust_cdd4b4b8f04d1bc0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cdd4b4b8f04d1bc0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cdd4b4b8f04d1bc0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cdd4b4b8f04d1bc0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cdd4b4b8f04d1bc0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cdd4b4b8f04d1bc0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cdd4b4b8f04d1bc0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cdd4b4b8f04d1bc0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cdd4b4b8f04d1bc0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cdd4b4b8f04d1bc0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cdd4b4b8f04d1bc0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cdd4b4b8f04d1bc0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cdd4b4b8f04d1bc0)]
    fn rust_cdd4b4b8f04d1bc0(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cdd4b4b8f04d1bc0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cdd4b4b8f04d1bc0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CDD4B4B8F04D1BC0,
        GROUP_NAME,
        "count_rust_d_d_cdd4b4b8f04d1bc0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cdd4b4b8f04d1bc0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cdd4b4b8f04d1bc0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cdd4b4b8f04d1bc0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cdd4b4b8f04d1bc0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cdd4b4b8f04d1bc0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cdd4b4b8f04d1bc0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cdd4b4b8f04d1bc0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cdd4b4b8f04d1bc0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cdd4b4b8f04d1bc0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cdd4b4b8f04d1bc0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cdd4b4b8f04d1bc0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cdd4b4b8f04d1bc0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cdd4b4b8f04d1bc0)]
    fn reference_cdd4b4b8f04d1bc0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cdd4b4b8f04d1bc0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cf825a573e65e146(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CF825A573E65E146,
        GROUP_NAME,
        "count_javascript_set_w_cf825a573e65e146"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cf825a573e65e146)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cf825a573e65e146)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cf825a573e65e146)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cf825a573e65e146)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cf825a573e65e146)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cf825a573e65e146)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cf825a573e65e146)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cf825a573e65e146)]
    #[bench::space_run(args = (8usize), setup = setup_native_cf825a573e65e146)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cf825a573e65e146)]
    #[bench::alternating(args = (10usize), setup = setup_native_cf825a573e65e146)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cf825a573e65e146)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cf825a573e65e146)]
    fn native_cf825a573e65e146(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cf825a573e65e146"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cf825a573e65e146(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_CF825A573E65E146, GROUP_NAME, "count_rust_set_w_cf825a573e65e146")]
    #[bench::empty(args = (0usize), setup = setup_rust_cf825a573e65e146)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cf825a573e65e146)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cf825a573e65e146)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cf825a573e65e146)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cf825a573e65e146)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cf825a573e65e146)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cf825a573e65e146)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cf825a573e65e146)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cf825a573e65e146)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cf825a573e65e146)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cf825a573e65e146)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cf825a573e65e146)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cf825a573e65e146)]
    fn rust_cf825a573e65e146(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cf825a573e65e146"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cf825a573e65e146(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CF825A573E65E146,
        GROUP_NAME,
        "count_rust_set_w_cf825a573e65e146"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cf825a573e65e146)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cf825a573e65e146)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cf825a573e65e146)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cf825a573e65e146)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cf825a573e65e146)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cf825a573e65e146)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cf825a573e65e146)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cf825a573e65e146)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cf825a573e65e146)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cf825a573e65e146)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cf825a573e65e146)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cf825a573e65e146)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cf825a573e65e146)]
    fn reference_cf825a573e65e146(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cf825a573e65e146"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ef792e8885fcee22(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EF792E8885FCEE22,
        GROUP_NAME,
        "count_rust_locator_hastext_ef792e8885fcee22"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ef792e8885fcee22)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ef792e8885fcee22)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ef792e8885fcee22)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ef792e8885fcee22)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ef792e8885fcee22)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ef792e8885fcee22)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ef792e8885fcee22)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ef792e8885fcee22)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ef792e8885fcee22)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ef792e8885fcee22)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ef792e8885fcee22)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ef792e8885fcee22)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ef792e8885fcee22)]
    fn rust_ef792e8885fcee22(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ef792e8885fcee22"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ef792e8885fcee22(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EF792E8885FCEE22,
        GROUP_NAME,
        "count_rust_locator_hastext_ef792e8885fcee22"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ef792e8885fcee22)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ef792e8885fcee22)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ef792e8885fcee22)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ef792e8885fcee22)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ef792e8885fcee22)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ef792e8885fcee22)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ef792e8885fcee22)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ef792e8885fcee22)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ef792e8885fcee22)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ef792e8885fcee22)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ef792e8885fcee22)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ef792e8885fcee22)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ef792e8885fcee22)]
    fn reference_ef792e8885fcee22(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ef792e8885fcee22"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d21b02eff92ac278(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D21B02EFF92AC278,
        GROUP_NAME,
        "count_javascript_pattern_d21b02eff92ac278"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d21b02eff92ac278)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d21b02eff92ac278)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d21b02eff92ac278)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d21b02eff92ac278)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d21b02eff92ac278)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d21b02eff92ac278)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d21b02eff92ac278)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d21b02eff92ac278)]
    #[bench::space_run(args = (8usize), setup = setup_native_d21b02eff92ac278)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d21b02eff92ac278)]
    #[bench::alternating(args = (10usize), setup = setup_native_d21b02eff92ac278)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d21b02eff92ac278)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d21b02eff92ac278)]
    fn native_d21b02eff92ac278(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d21b02eff92ac278"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d21b02eff92ac278(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D21B02EFF92AC278,
        GROUP_NAME,
        "count_rust_pattern_d21b02eff92ac278"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d21b02eff92ac278)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d21b02eff92ac278)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d21b02eff92ac278)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d21b02eff92ac278)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d21b02eff92ac278)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d21b02eff92ac278)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d21b02eff92ac278)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d21b02eff92ac278)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d21b02eff92ac278)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d21b02eff92ac278)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d21b02eff92ac278)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d21b02eff92ac278)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d21b02eff92ac278)]
    fn rust_d21b02eff92ac278(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d21b02eff92ac278"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d21b02eff92ac278(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D21B02EFF92AC278,
        GROUP_NAME,
        "count_rust_pattern_d21b02eff92ac278"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d21b02eff92ac278)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d21b02eff92ac278)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d21b02eff92ac278)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d21b02eff92ac278)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d21b02eff92ac278)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d21b02eff92ac278)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d21b02eff92ac278)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d21b02eff92ac278)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d21b02eff92ac278)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d21b02eff92ac278)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d21b02eff92ac278)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d21b02eff92ac278)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d21b02eff92ac278)]
    fn reference_d21b02eff92ac278(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d21b02eff92ac278"
        );
        std::hint::black_box(result)
    }
    fn setup_native_00d1bf00dc6d2df7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_00D1BF00DC6D2DF7,
        GROUP_NAME,
        "count_javascript_w_00d1bf00dc6d2df7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_00d1bf00dc6d2df7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_00d1bf00dc6d2df7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_00d1bf00dc6d2df7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_00d1bf00dc6d2df7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_00d1bf00dc6d2df7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_00d1bf00dc6d2df7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_00d1bf00dc6d2df7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_00d1bf00dc6d2df7)]
    #[bench::space_run(args = (8usize), setup = setup_native_00d1bf00dc6d2df7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_00d1bf00dc6d2df7)]
    #[bench::alternating(args = (10usize), setup = setup_native_00d1bf00dc6d2df7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_00d1bf00dc6d2df7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_00d1bf00dc6d2df7)]
    fn native_00d1bf00dc6d2df7(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_00d1bf00dc6d2df7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_00d1bf00dc6d2df7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_00D1BF00DC6D2DF7, GROUP_NAME, "count_rust_w_00d1bf00dc6d2df7")]
    #[bench::empty(args = (0usize), setup = setup_rust_00d1bf00dc6d2df7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_00d1bf00dc6d2df7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_00d1bf00dc6d2df7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_00d1bf00dc6d2df7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_00d1bf00dc6d2df7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_00d1bf00dc6d2df7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_00d1bf00dc6d2df7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_00d1bf00dc6d2df7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_00d1bf00dc6d2df7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_00d1bf00dc6d2df7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_00d1bf00dc6d2df7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_00d1bf00dc6d2df7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_00d1bf00dc6d2df7)]
    fn rust_00d1bf00dc6d2df7(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_00d1bf00dc6d2df7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_00d1bf00dc6d2df7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_00D1BF00DC6D2DF7,
        GROUP_NAME,
        "count_rust_w_00d1bf00dc6d2df7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_00d1bf00dc6d2df7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_00d1bf00dc6d2df7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_00d1bf00dc6d2df7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_00d1bf00dc6d2df7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_00d1bf00dc6d2df7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_00d1bf00dc6d2df7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_00d1bf00dc6d2df7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_00d1bf00dc6d2df7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_00d1bf00dc6d2df7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_00d1bf00dc6d2df7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_00d1bf00dc6d2df7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_00d1bf00dc6d2df7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_00d1bf00dc6d2df7)]
    fn reference_00d1bf00dc6d2df7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_00d1bf00dc6d2df7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_24a8e878622e31dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_24A8E878622E31DC,
        GROUP_NAME,
        "count_rust_gen_gen_stop_24a8e878622e31dc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_24a8e878622e31dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_24a8e878622e31dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_24a8e878622e31dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_24a8e878622e31dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_24a8e878622e31dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_24a8e878622e31dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_24a8e878622e31dc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_24a8e878622e31dc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_24a8e878622e31dc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_24a8e878622e31dc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_24a8e878622e31dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_24a8e878622e31dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_24a8e878622e31dc)]
    fn rust_24a8e878622e31dc(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_24a8e878622e31dc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_24a8e878622e31dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_24A8E878622E31DC,
        GROUP_NAME,
        "count_rust_gen_gen_stop_24a8e878622e31dc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_24a8e878622e31dc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_24a8e878622e31dc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_24a8e878622e31dc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_24a8e878622e31dc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_24a8e878622e31dc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_24a8e878622e31dc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_24a8e878622e31dc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_24a8e878622e31dc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_24a8e878622e31dc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_24a8e878622e31dc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_24a8e878622e31dc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_24a8e878622e31dc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_24a8e878622e31dc)]
    fn reference_24a8e878622e31dc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_24a8e878622e31dc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0716e1e2872c514b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0716E1E2872C514B,
        GROUP_NAME,
        "count_javascript_d_0716e1e2872c514b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0716e1e2872c514b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0716e1e2872c514b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0716e1e2872c514b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0716e1e2872c514b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0716e1e2872c514b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0716e1e2872c514b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0716e1e2872c514b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0716e1e2872c514b)]
    #[bench::space_run(args = (8usize), setup = setup_native_0716e1e2872c514b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0716e1e2872c514b)]
    #[bench::alternating(args = (10usize), setup = setup_native_0716e1e2872c514b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0716e1e2872c514b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0716e1e2872c514b)]
    fn native_0716e1e2872c514b(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0716e1e2872c514b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0716e1e2872c514b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0716E1E2872C514B, GROUP_NAME, "count_rust_d_0716e1e2872c514b")]
    #[bench::empty(args = (0usize), setup = setup_rust_0716e1e2872c514b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0716e1e2872c514b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0716e1e2872c514b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0716e1e2872c514b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0716e1e2872c514b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0716e1e2872c514b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0716e1e2872c514b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0716e1e2872c514b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0716e1e2872c514b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0716e1e2872c514b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0716e1e2872c514b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0716e1e2872c514b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0716e1e2872c514b)]
    fn rust_0716e1e2872c514b(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0716e1e2872c514b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0716e1e2872c514b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0716E1E2872C514B,
        GROUP_NAME,
        "count_rust_d_0716e1e2872c514b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0716e1e2872c514b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0716e1e2872c514b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0716e1e2872c514b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0716e1e2872c514b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0716e1e2872c514b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0716e1e2872c514b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0716e1e2872c514b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0716e1e2872c514b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0716e1e2872c514b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0716e1e2872c514b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0716e1e2872c514b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0716e1e2872c514b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0716e1e2872c514b)]
    fn reference_0716e1e2872c514b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0716e1e2872c514b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0aba3df3b8356dc3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0ABA3DF3B8356DC3,
        GROUP_NAME,
        "count_javascript_readonlyarray_type_w_0aba3df3b8356dc3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0aba3df3b8356dc3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0aba3df3b8356dc3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0aba3df3b8356dc3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0aba3df3b8356dc3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0aba3df3b8356dc3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0aba3df3b8356dc3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0aba3df3b8356dc3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0aba3df3b8356dc3)]
    #[bench::space_run(args = (8usize), setup = setup_native_0aba3df3b8356dc3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0aba3df3b8356dc3)]
    #[bench::alternating(args = (10usize), setup = setup_native_0aba3df3b8356dc3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0aba3df3b8356dc3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0aba3df3b8356dc3)]
    fn native_0aba3df3b8356dc3(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0aba3df3b8356dc3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0aba3df3b8356dc3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0ABA3DF3B8356DC3,
        GROUP_NAME,
        "count_rust_readonlyarray_type_w_0aba3df3b8356dc3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0aba3df3b8356dc3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0aba3df3b8356dc3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0aba3df3b8356dc3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0aba3df3b8356dc3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0aba3df3b8356dc3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0aba3df3b8356dc3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0aba3df3b8356dc3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0aba3df3b8356dc3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0aba3df3b8356dc3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0aba3df3b8356dc3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0aba3df3b8356dc3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0aba3df3b8356dc3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0aba3df3b8356dc3)]
    fn rust_0aba3df3b8356dc3(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0aba3df3b8356dc3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0aba3df3b8356dc3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0ABA3DF3B8356DC3,
        GROUP_NAME,
        "count_rust_readonlyarray_type_w_0aba3df3b8356dc3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0aba3df3b8356dc3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0aba3df3b8356dc3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0aba3df3b8356dc3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0aba3df3b8356dc3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0aba3df3b8356dc3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0aba3df3b8356dc3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0aba3df3b8356dc3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0aba3df3b8356dc3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0aba3df3b8356dc3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0aba3df3b8356dc3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0aba3df3b8356dc3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0aba3df3b8356dc3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0aba3df3b8356dc3)]
    fn reference_0aba3df3b8356dc3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0aba3df3b8356dc3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0b37ec34e4e3b2c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0B37EC34E4E3B2C9,
        GROUP_NAME,
        "count_javascript_hexdigits_da_f_0b37ec34e4e3b2c9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0b37ec34e4e3b2c9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0b37ec34e4e3b2c9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0b37ec34e4e3b2c9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0b37ec34e4e3b2c9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0b37ec34e4e3b2c9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0b37ec34e4e3b2c9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0b37ec34e4e3b2c9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0b37ec34e4e3b2c9)]
    #[bench::space_run(args = (8usize), setup = setup_native_0b37ec34e4e3b2c9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0b37ec34e4e3b2c9)]
    #[bench::alternating(args = (10usize), setup = setup_native_0b37ec34e4e3b2c9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0b37ec34e4e3b2c9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0b37ec34e4e3b2c9)]
    fn native_0b37ec34e4e3b2c9(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0b37ec34e4e3b2c9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0b37ec34e4e3b2c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0B37EC34E4E3B2C9,
        GROUP_NAME,
        "count_rust_hexdigits_da_f_0b37ec34e4e3b2c9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0b37ec34e4e3b2c9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0b37ec34e4e3b2c9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0b37ec34e4e3b2c9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0b37ec34e4e3b2c9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0b37ec34e4e3b2c9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0b37ec34e4e3b2c9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0b37ec34e4e3b2c9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0b37ec34e4e3b2c9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0b37ec34e4e3b2c9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0b37ec34e4e3b2c9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0b37ec34e4e3b2c9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0b37ec34e4e3b2c9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0b37ec34e4e3b2c9)]
    fn rust_0b37ec34e4e3b2c9(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0b37ec34e4e3b2c9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0b37ec34e4e3b2c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0B37EC34E4E3B2C9,
        GROUP_NAME,
        "count_rust_hexdigits_da_f_0b37ec34e4e3b2c9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0b37ec34e4e3b2c9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0b37ec34e4e3b2c9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0b37ec34e4e3b2c9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0b37ec34e4e3b2c9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0b37ec34e4e3b2c9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0b37ec34e4e3b2c9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0b37ec34e4e3b2c9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0b37ec34e4e3b2c9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0b37ec34e4e3b2c9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0b37ec34e4e3b2c9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0b37ec34e4e3b2c9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0b37ec34e4e3b2c9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0b37ec34e4e3b2c9)]
    fn reference_0b37ec34e4e3b2c9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0b37ec34e4e3b2c9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0d99fe9668e598d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0D99FE9668E598D9,
        GROUP_NAME,
        "count_javascript_vite_asset_w_0d99fe9668e598d9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0d99fe9668e598d9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0d99fe9668e598d9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0d99fe9668e598d9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0d99fe9668e598d9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0d99fe9668e598d9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0d99fe9668e598d9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0d99fe9668e598d9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0d99fe9668e598d9)]
    #[bench::space_run(args = (8usize), setup = setup_native_0d99fe9668e598d9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0d99fe9668e598d9)]
    #[bench::alternating(args = (10usize), setup = setup_native_0d99fe9668e598d9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0d99fe9668e598d9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0d99fe9668e598d9)]
    fn native_0d99fe9668e598d9(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0d99fe9668e598d9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0d99fe9668e598d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0D99FE9668E598D9,
        GROUP_NAME,
        "count_rust_vite_asset_w_0d99fe9668e598d9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0d99fe9668e598d9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0d99fe9668e598d9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0d99fe9668e598d9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0d99fe9668e598d9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0d99fe9668e598d9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0d99fe9668e598d9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0d99fe9668e598d9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0d99fe9668e598d9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0d99fe9668e598d9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0d99fe9668e598d9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0d99fe9668e598d9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0d99fe9668e598d9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0d99fe9668e598d9)]
    fn rust_0d99fe9668e598d9(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0d99fe9668e598d9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0d99fe9668e598d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0D99FE9668E598D9,
        GROUP_NAME,
        "count_rust_vite_asset_w_0d99fe9668e598d9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0d99fe9668e598d9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0d99fe9668e598d9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0d99fe9668e598d9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0d99fe9668e598d9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0d99fe9668e598d9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0d99fe9668e598d9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0d99fe9668e598d9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0d99fe9668e598d9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0d99fe9668e598d9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0d99fe9668e598d9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0d99fe9668e598d9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0d99fe9668e598d9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0d99fe9668e598d9)]
    fn reference_0d99fe9668e598d9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0d99fe9668e598d9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1b383e0fcc912724(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1B383E0FCC912724,
        GROUP_NAME,
        "count_javascript_d_1b383e0fcc912724"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1b383e0fcc912724)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1b383e0fcc912724)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1b383e0fcc912724)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1b383e0fcc912724)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1b383e0fcc912724)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1b383e0fcc912724)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1b383e0fcc912724)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1b383e0fcc912724)]
    #[bench::space_run(args = (8usize), setup = setup_native_1b383e0fcc912724)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1b383e0fcc912724)]
    #[bench::alternating(args = (10usize), setup = setup_native_1b383e0fcc912724)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1b383e0fcc912724)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1b383e0fcc912724)]
    fn native_1b383e0fcc912724(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1b383e0fcc912724"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1b383e0fcc912724(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1B383E0FCC912724, GROUP_NAME, "count_rust_d_1b383e0fcc912724")]
    #[bench::empty(args = (0usize), setup = setup_rust_1b383e0fcc912724)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1b383e0fcc912724)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1b383e0fcc912724)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1b383e0fcc912724)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1b383e0fcc912724)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1b383e0fcc912724)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1b383e0fcc912724)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1b383e0fcc912724)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1b383e0fcc912724)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1b383e0fcc912724)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1b383e0fcc912724)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1b383e0fcc912724)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1b383e0fcc912724)]
    fn rust_1b383e0fcc912724(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1b383e0fcc912724"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1b383e0fcc912724(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1B383E0FCC912724,
        GROUP_NAME,
        "count_rust_d_1b383e0fcc912724"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1b383e0fcc912724)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1b383e0fcc912724)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1b383e0fcc912724)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1b383e0fcc912724)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1b383e0fcc912724)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1b383e0fcc912724)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1b383e0fcc912724)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1b383e0fcc912724)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1b383e0fcc912724)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1b383e0fcc912724)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1b383e0fcc912724)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1b383e0fcc912724)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1b383e0fcc912724)]
    fn reference_1b383e0fcc912724(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1b383e0fcc912724"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1cd6785c8f4721bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1CD6785C8F4721BF,
        GROUP_NAME,
        "count_rust_screen_1cd6785c8f4721bf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1cd6785c8f4721bf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1cd6785c8f4721bf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1cd6785c8f4721bf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1cd6785c8f4721bf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1cd6785c8f4721bf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1cd6785c8f4721bf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1cd6785c8f4721bf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1cd6785c8f4721bf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1cd6785c8f4721bf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1cd6785c8f4721bf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1cd6785c8f4721bf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1cd6785c8f4721bf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1cd6785c8f4721bf)]
    fn rust_1cd6785c8f4721bf(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1cd6785c8f4721bf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1cd6785c8f4721bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1CD6785C8F4721BF,
        GROUP_NAME,
        "count_rust_screen_1cd6785c8f4721bf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1cd6785c8f4721bf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1cd6785c8f4721bf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1cd6785c8f4721bf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1cd6785c8f4721bf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1cd6785c8f4721bf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1cd6785c8f4721bf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1cd6785c8f4721bf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1cd6785c8f4721bf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1cd6785c8f4721bf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1cd6785c8f4721bf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1cd6785c8f4721bf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1cd6785c8f4721bf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1cd6785c8f4721bf)]
    fn reference_1cd6785c8f4721bf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1cd6785c8f4721bf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_20da90b1f4613e2c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_20DA90B1F4613E2C,
        GROUP_NAME,
        "count_rust_nextmarker_nextmarker_20da90b1f4613e2c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_20da90b1f4613e2c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_20da90b1f4613e2c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_20da90b1f4613e2c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_20da90b1f4613e2c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_20da90b1f4613e2c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_20da90b1f4613e2c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_20da90b1f4613e2c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_20da90b1f4613e2c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_20da90b1f4613e2c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_20da90b1f4613e2c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_20da90b1f4613e2c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_20da90b1f4613e2c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_20da90b1f4613e2c)]
    fn rust_20da90b1f4613e2c(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_20da90b1f4613e2c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_20da90b1f4613e2c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_20DA90B1F4613E2C,
        GROUP_NAME,
        "count_rust_nextmarker_nextmarker_20da90b1f4613e2c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_20da90b1f4613e2c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_20da90b1f4613e2c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_20da90b1f4613e2c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_20da90b1f4613e2c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_20da90b1f4613e2c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_20da90b1f4613e2c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_20da90b1f4613e2c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_20da90b1f4613e2c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_20da90b1f4613e2c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_20da90b1f4613e2c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_20da90b1f4613e2c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_20da90b1f4613e2c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_20da90b1f4613e2c)]
    fn reference_20da90b1f4613e2c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_20da90b1f4613e2c"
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
                criterion::BenchmarkId::new(NATIVE_77407F20DCDF510F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_77407f20dcdf510f(regime);
                    bencher.iter(|| native_77407f20dcdf510f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_77407F20DCDF510F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_77407f20dcdf510f(regime);
                    bencher.iter(|| rust_77407f20dcdf510f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_77407F20DCDF510F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_77407f20dcdf510f(regime);
                    bencher.iter(|| reference_77407f20dcdf510f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7F782D4181897FA6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7f782d4181897fa6(regime);
                    bencher.iter(|| rust_7f782d4181897fa6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7F782D4181897FA6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7f782d4181897fa6(regime);
                    bencher.iter(|| reference_7f782d4181897fa6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7FE75796419036DB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7fe75796419036db(regime);
                    bencher.iter(|| native_7fe75796419036db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7FE75796419036DB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7fe75796419036db(regime);
                    bencher.iter(|| rust_7fe75796419036db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7FE75796419036DB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7fe75796419036db(regime);
                    bencher.iter(|| reference_7fe75796419036db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_939E4F9AA6B36A4C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_939e4f9aa6b36a4c(regime);
                    bencher.iter(|| rust_939e4f9aa6b36a4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_939E4F9AA6B36A4C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_939e4f9aa6b36a4c(regime);
                    bencher.iter(|| reference_939e4f9aa6b36a4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BEA2F2FCE6CAFF68.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bea2f2fce6caff68(regime);
                    bencher.iter(|| native_bea2f2fce6caff68(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BEA2F2FCE6CAFF68.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bea2f2fce6caff68(regime);
                    bencher.iter(|| rust_bea2f2fce6caff68(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BEA2F2FCE6CAFF68.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bea2f2fce6caff68(regime);
                    bencher.iter(|| reference_bea2f2fce6caff68(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BECA670AD5902772.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_beca670ad5902772(regime);
                    bencher.iter(|| rust_beca670ad5902772(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BECA670AD5902772.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_beca670ad5902772(regime);
                    bencher.iter(|| reference_beca670ad5902772(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A18BAE1879900363.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a18bae1879900363(regime);
                    bencher.iter(|| native_a18bae1879900363(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A18BAE1879900363.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a18bae1879900363(regime);
                    bencher.iter(|| rust_a18bae1879900363(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A18BAE1879900363.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a18bae1879900363(regime);
                    bencher.iter(|| reference_a18bae1879900363(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F585B45245E4403B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f585b45245e4403b(regime);
                    bencher.iter(|| native_f585b45245e4403b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F585B45245E4403B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f585b45245e4403b(regime);
                    bencher.iter(|| rust_f585b45245e4403b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F585B45245E4403B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f585b45245e4403b(regime);
                    bencher.iter(|| reference_f585b45245e4403b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6FB84FE0D71ACD9D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6fb84fe0d71acd9d(regime);
                    bencher.iter(|| native_6fb84fe0d71acd9d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6FB84FE0D71ACD9D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6fb84fe0d71acd9d(regime);
                    bencher.iter(|| rust_6fb84fe0d71acd9d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6FB84FE0D71ACD9D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6fb84fe0d71acd9d(regime);
                    bencher.iter(|| reference_6fb84fe0d71acd9d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6BBF4443C81FF35E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6bbf4443c81ff35e(regime);
                    bencher.iter(|| native_6bbf4443c81ff35e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6BBF4443C81FF35E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6bbf4443c81ff35e(regime);
                    bencher.iter(|| rust_6bbf4443c81ff35e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6BBF4443C81FF35E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6bbf4443c81ff35e(regime);
                    bencher.iter(|| reference_6bbf4443c81ff35e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C6D87A628EBF1A3E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c6d87a628ebf1a3e(regime);
                    bencher.iter(|| rust_c6d87a628ebf1a3e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C6D87A628EBF1A3E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c6d87a628ebf1a3e(regime);
                    bencher.iter(|| reference_c6d87a628ebf1a3e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3FC249D09B6EB614.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3fc249d09b6eb614(regime);
                    bencher.iter(|| native_3fc249d09b6eb614(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3FC249D09B6EB614.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3fc249d09b6eb614(regime);
                    bencher.iter(|| rust_3fc249d09b6eb614(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3FC249D09B6EB614.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3fc249d09b6eb614(regime);
                    bencher.iter(|| reference_3fc249d09b6eb614(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6571C636772A9DF9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6571c636772a9df9(regime);
                    bencher.iter(|| native_6571c636772a9df9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6571C636772A9DF9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6571c636772a9df9(regime);
                    bencher.iter(|| rust_6571c636772a9df9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6571C636772A9DF9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6571c636772a9df9(regime);
                    bencher.iter(|| reference_6571c636772a9df9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7BED8006703EE9A3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7bed8006703ee9a3(regime);
                    bencher.iter(|| native_7bed8006703ee9a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7BED8006703EE9A3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7bed8006703ee9a3(regime);
                    bencher.iter(|| rust_7bed8006703ee9a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7BED8006703EE9A3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7bed8006703ee9a3(regime);
                    bencher.iter(|| reference_7bed8006703ee9a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B12AB32F0A0BA078.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b12ab32f0a0ba078(regime);
                    bencher.iter(|| native_b12ab32f0a0ba078(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B12AB32F0A0BA078.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b12ab32f0a0ba078(regime);
                    bencher.iter(|| rust_b12ab32f0a0ba078(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B12AB32F0A0BA078.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b12ab32f0a0ba078(regime);
                    bencher.iter(|| reference_b12ab32f0a0ba078(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1CF136F2071F7CC9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1cf136f2071f7cc9(regime);
                    bencher.iter(|| native_1cf136f2071f7cc9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1CF136F2071F7CC9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1cf136f2071f7cc9(regime);
                    bencher.iter(|| rust_1cf136f2071f7cc9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1CF136F2071F7CC9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1cf136f2071f7cc9(regime);
                    bencher.iter(|| reference_1cf136f2071f7cc9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1D2EB701E0C413DD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1d2eb701e0c413dd(regime);
                    bencher.iter(|| rust_1d2eb701e0c413dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1D2EB701E0C413DD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1d2eb701e0c413dd(regime);
                    bencher.iter(|| reference_1d2eb701e0c413dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8A435C76FC59D704.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8a435c76fc59d704(regime);
                    bencher.iter(|| native_8a435c76fc59d704(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8A435C76FC59D704.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8a435c76fc59d704(regime);
                    bencher.iter(|| rust_8a435c76fc59d704(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8A435C76FC59D704.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8a435c76fc59d704(regime);
                    bencher.iter(|| reference_8a435c76fc59d704(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C485DD9FB3018E0E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c485dd9fb3018e0e(regime);
                    bencher.iter(|| native_c485dd9fb3018e0e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C485DD9FB3018E0E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c485dd9fb3018e0e(regime);
                    bencher.iter(|| rust_c485dd9fb3018e0e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C485DD9FB3018E0E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c485dd9fb3018e0e(regime);
                    bencher.iter(|| reference_c485dd9fb3018e0e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CDD4B4B8F04D1BC0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cdd4b4b8f04d1bc0(regime);
                    bencher.iter(|| native_cdd4b4b8f04d1bc0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CDD4B4B8F04D1BC0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cdd4b4b8f04d1bc0(regime);
                    bencher.iter(|| rust_cdd4b4b8f04d1bc0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CDD4B4B8F04D1BC0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cdd4b4b8f04d1bc0(regime);
                    bencher.iter(|| reference_cdd4b4b8f04d1bc0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CF825A573E65E146.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cf825a573e65e146(regime);
                    bencher.iter(|| native_cf825a573e65e146(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CF825A573E65E146.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cf825a573e65e146(regime);
                    bencher.iter(|| rust_cf825a573e65e146(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CF825A573E65E146.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cf825a573e65e146(regime);
                    bencher.iter(|| reference_cf825a573e65e146(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EF792E8885FCEE22.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ef792e8885fcee22(regime);
                    bencher.iter(|| rust_ef792e8885fcee22(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EF792E8885FCEE22.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ef792e8885fcee22(regime);
                    bencher.iter(|| reference_ef792e8885fcee22(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D21B02EFF92AC278.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d21b02eff92ac278(regime);
                    bencher.iter(|| native_d21b02eff92ac278(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D21B02EFF92AC278.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d21b02eff92ac278(regime);
                    bencher.iter(|| rust_d21b02eff92ac278(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D21B02EFF92AC278.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d21b02eff92ac278(regime);
                    bencher.iter(|| reference_d21b02eff92ac278(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_00D1BF00DC6D2DF7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_00d1bf00dc6d2df7(regime);
                    bencher.iter(|| native_00d1bf00dc6d2df7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_00D1BF00DC6D2DF7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_00d1bf00dc6d2df7(regime);
                    bencher.iter(|| rust_00d1bf00dc6d2df7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_00D1BF00DC6D2DF7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_00d1bf00dc6d2df7(regime);
                    bencher.iter(|| reference_00d1bf00dc6d2df7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_24A8E878622E31DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_24a8e878622e31dc(regime);
                    bencher.iter(|| rust_24a8e878622e31dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_24A8E878622E31DC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_24a8e878622e31dc(regime);
                    bencher.iter(|| reference_24a8e878622e31dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0716E1E2872C514B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0716e1e2872c514b(regime);
                    bencher.iter(|| native_0716e1e2872c514b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0716E1E2872C514B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0716e1e2872c514b(regime);
                    bencher.iter(|| rust_0716e1e2872c514b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0716E1E2872C514B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0716e1e2872c514b(regime);
                    bencher.iter(|| reference_0716e1e2872c514b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0ABA3DF3B8356DC3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0aba3df3b8356dc3(regime);
                    bencher.iter(|| native_0aba3df3b8356dc3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0ABA3DF3B8356DC3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0aba3df3b8356dc3(regime);
                    bencher.iter(|| rust_0aba3df3b8356dc3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0ABA3DF3B8356DC3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0aba3df3b8356dc3(regime);
                    bencher.iter(|| reference_0aba3df3b8356dc3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0B37EC34E4E3B2C9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0b37ec34e4e3b2c9(regime);
                    bencher.iter(|| native_0b37ec34e4e3b2c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0B37EC34E4E3B2C9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0b37ec34e4e3b2c9(regime);
                    bencher.iter(|| rust_0b37ec34e4e3b2c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0B37EC34E4E3B2C9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0b37ec34e4e3b2c9(regime);
                    bencher.iter(|| reference_0b37ec34e4e3b2c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0D99FE9668E598D9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0d99fe9668e598d9(regime);
                    bencher.iter(|| native_0d99fe9668e598d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0D99FE9668E598D9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0d99fe9668e598d9(regime);
                    bencher.iter(|| rust_0d99fe9668e598d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0D99FE9668E598D9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0d99fe9668e598d9(regime);
                    bencher.iter(|| reference_0d99fe9668e598d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1B383E0FCC912724.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1b383e0fcc912724(regime);
                    bencher.iter(|| native_1b383e0fcc912724(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1B383E0FCC912724.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1b383e0fcc912724(regime);
                    bencher.iter(|| rust_1b383e0fcc912724(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1B383E0FCC912724.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1b383e0fcc912724(regime);
                    bencher.iter(|| reference_1b383e0fcc912724(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1CD6785C8F4721BF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1cd6785c8f4721bf(regime);
                    bencher.iter(|| rust_1cd6785c8f4721bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1CD6785C8F4721BF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1cd6785c8f4721bf(regime);
                    bencher.iter(|| reference_1cd6785c8f4721bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_20DA90B1F4613E2C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_20da90b1f4613e2c(regime);
                    bencher.iter(|| rust_20da90b1f4613e2c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_20DA90B1F4613E2C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_20da90b1f4613e2c(regime);
                    bencher.iter(|| reference_20da90b1f4613e2c(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_77407F20DCDF510F , RUST_77407F20DCDF510F , REFERENCE_77407F20DCDF510F , RUST_7F782D4181897FA6 , REFERENCE_7F782D4181897FA6 , NATIVE_7FE75796419036DB , RUST_7FE75796419036DB , REFERENCE_7FE75796419036DB , RUST_939E4F9AA6B36A4C , REFERENCE_939E4F9AA6B36A4C , NATIVE_BEA2F2FCE6CAFF68 , RUST_BEA2F2FCE6CAFF68 , REFERENCE_BEA2F2FCE6CAFF68 , RUST_BECA670AD5902772 , REFERENCE_BECA670AD5902772 , NATIVE_A18BAE1879900363 , RUST_A18BAE1879900363 , REFERENCE_A18BAE1879900363 , NATIVE_F585B45245E4403B , RUST_F585B45245E4403B , REFERENCE_F585B45245E4403B , NATIVE_6FB84FE0D71ACD9D , RUST_6FB84FE0D71ACD9D , REFERENCE_6FB84FE0D71ACD9D , NATIVE_6BBF4443C81FF35E , RUST_6BBF4443C81FF35E , REFERENCE_6BBF4443C81FF35E , RUST_C6D87A628EBF1A3E , REFERENCE_C6D87A628EBF1A3E , NATIVE_3FC249D09B6EB614 , RUST_3FC249D09B6EB614 , REFERENCE_3FC249D09B6EB614 , NATIVE_6571C636772A9DF9 , RUST_6571C636772A9DF9 , REFERENCE_6571C636772A9DF9 , NATIVE_7BED8006703EE9A3 , RUST_7BED8006703EE9A3 , REFERENCE_7BED8006703EE9A3 , NATIVE_B12AB32F0A0BA078 , RUST_B12AB32F0A0BA078 , REFERENCE_B12AB32F0A0BA078 , NATIVE_1CF136F2071F7CC9 , RUST_1CF136F2071F7CC9 , REFERENCE_1CF136F2071F7CC9 , RUST_1D2EB701E0C413DD , REFERENCE_1D2EB701E0C413DD , NATIVE_8A435C76FC59D704 , RUST_8A435C76FC59D704 , REFERENCE_8A435C76FC59D704 , NATIVE_C485DD9FB3018E0E , RUST_C485DD9FB3018E0E , REFERENCE_C485DD9FB3018E0E , NATIVE_CDD4B4B8F04D1BC0 , RUST_CDD4B4B8F04D1BC0 , REFERENCE_CDD4B4B8F04D1BC0 , NATIVE_CF825A573E65E146 , RUST_CF825A573E65E146 , REFERENCE_CF825A573E65E146 , RUST_EF792E8885FCEE22 , REFERENCE_EF792E8885FCEE22 , NATIVE_D21B02EFF92AC278 , RUST_D21B02EFF92AC278 , REFERENCE_D21B02EFF92AC278 , NATIVE_00D1BF00DC6D2DF7 , RUST_00D1BF00DC6D2DF7 , REFERENCE_00D1BF00DC6D2DF7 , RUST_24A8E878622E31DC , REFERENCE_24A8E878622E31DC , NATIVE_0716E1E2872C514B , RUST_0716E1E2872C514B , REFERENCE_0716E1E2872C514B , NATIVE_0ABA3DF3B8356DC3 , RUST_0ABA3DF3B8356DC3 , REFERENCE_0ABA3DF3B8356DC3 , NATIVE_0B37EC34E4E3B2C9 , RUST_0B37EC34E4E3B2C9 , REFERENCE_0B37EC34E4E3B2C9 , NATIVE_0D99FE9668E598D9 , RUST_0D99FE9668E598D9 , REFERENCE_0D99FE9668E598D9 , NATIVE_1B383E0FCC912724 , RUST_1B383E0FCC912724 , REFERENCE_1B383E0FCC912724 , RUST_1CD6785C8F4721BF , REFERENCE_1CD6785C8F4721BF , RUST_20DA90B1F4613E2C , REFERENCE_20DA90B1F4613E2C] , } , } ,);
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
