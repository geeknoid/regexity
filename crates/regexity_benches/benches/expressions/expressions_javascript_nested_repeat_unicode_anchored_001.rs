//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_nested_repeat_unicode_anchored_001";
regexity::regex!(
    Native0,
    "^(application\\/json|application\\/.*?\\+json|text\\/(x-)?json)(;\\s*charset=.*)?$",
    dialect = JavaScript
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "^(application\\/json|application\\/.*?\\+json|text\\/(x-)?json)(;\\s*charset=.*)?$",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "^(application\\/xml|application\\/.*?\\+xml|text\\/xml)(;\\s*charset=.*)?$",
    dialect = JavaScript
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "^(application\\/xml|application\\/.*?\\+xml|text\\/xml)(;\\s*charset=.*)?$",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "^(>=|[~^]|)(0|[1-9]\\d*)\\.(0|[1-9]\\d*)\\.(0|[1-9]\\d*)(-(0|[1-9]\\d*|\\d*[a-zA-Z-][0-9a-zA-Z-]*)(\\.(0|[1-9]\\d*|\\d*[a-zA-Z-][0-9a-zA-Z-]*))*)?(\\+[0-9a-zA-Z-]+(\\.[0-9a-zA-Z-]+)*)?$",
    dialect = JavaScript
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "^(>=|[~^]|)(0|[1-9]\\d*)\\.(0|[1-9]\\d*)\\.(0|[1-9]\\d*)(-(0|[1-9]\\d*|\\d*[a-zA-Z-][0-9a-zA-Z-]*)(\\.(0|[1-9]\\d*|\\d*[a-zA-Z-][0-9a-zA-Z-]*))*)?(\\+[0-9a-zA-Z-]+(\\.[0-9a-zA-Z-]+)*)?$",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "^[a-zA-Z][a-zA-Z0-9]*(-[a-zA-Z0-9.\\-_\\u00B7\\u00C0-\\u00D6\\u00D8-\\u00F6\\u00F8-\\u037D\\u037F-\\u1FFF\\u200C-\\u200D\\u203F-\\u2040\\u2070-\\u218F\\u2C00-\\u2FEF\\u3001-\\uD7FF\\uF900-\\uFDCF\\uFDF0-\\uFFFD\\u{10000}-\\u{EFFFF}]*)?$",
    dialect = JavaScript
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "^[a-zA-Z][a-zA-Z0-9]*(-[a-zA-Z0-9.\\-_\\u00B7\\u00C0-\\u00D6\\u00D8-\\u00F6\\u00F8-\\u037D\\u037F-\\u1FFF\\u200C-\\u200D\\u203F-\\u2040\\u2070-\\u218F\\u2C00-\\u2FEF\\u3001-\\uD7FF\\uF900-\\uFDCF\\uFDF0-\\uFFFD\\u{10000}-\\u{EFFFF}]*)?$",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "^[A-Z]\\w*(?:\\.[A-Z]\\w*)*$",
    dialect = JavaScript
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^[A-Z]\\w*(?:\\.[A-Z]\\w*)*$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "^[jt]sconfig\\.(.+\\.)?json$",
    dialect = JavaScript
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^[jt]sconfig\\.(.+\\.)?json$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^([^\\S\\n\\r]*[\\n\\r])+", dialect = JavaScript);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^([^\\S\\n\\r]*[\\n\\r])+", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^[^/@#:.]+(?:\\.[^/@#:.]+)+", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^[^/@#:.]+(?:\\.[^/@#:.]+)+", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^[^-]+(-rc\\.[0-9]+)?$", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^[^-]+(-rc\\.[0-9]+)?$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^\\d+(,\\s*\\d*)?$", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^\\d+(,\\s*\\d*)?$", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^\\d+(?:\\.\\d+){0,3}$", dialect = JavaScript);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^\\d+(?:\\.\\d+){0,3}$", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "^\\d+\\.\\d+\\.\\d+(-\\d+)?$",
    dialect = JavaScript
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^\\d+\\.\\d+\\.\\d+(-\\d+)?$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "^\\d+\\.\\d+\\.\\d+(?:-[\\w.-]+)?(?:\\+[\\w.-]+)?$",
    dialect = JavaScript
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "^\\d+\\.\\d+\\.\\d+(?:-[\\w.-]+)?(?:\\+[\\w.-]+)?$",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "^\\s+at(?:.*[/\\\\])?(?:@jest[/\\\\][^/\\\\]+|[^/\\\\]*jest[^/\\\\]*)[/\\\\](?:build|node_modules)[/\\\\]",
    dialect = JavaScript
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "^\\s+at(?:.*[/\\\\])?(?:@jest[/\\\\][^/\\\\]+|[^/\\\\]*jest[^/\\\\]*)[/\\\\](?:build|node_modules)[/\\\\]",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^\\w+-loader(?:\\?\\S*)?!", dialect = JavaScript);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^\\w+-loader(?:\\?\\S*)?!", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "^(?:\\s*\\/\\/[^\\r\\n]*|\\s*\\/\\*[\\s\\S]*?\\*\\/|\\s*)+",
    dialect = JavaScript
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "^(?:\\s*\\/\\/[^\\r\\n]*|\\s*\\/\\*[\\s\\S]*?\\*\\/|\\s*)+",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "^\\d{1,3}(\\.\\d{1,3}){3}(:\\d+)?$",
    dialect = JavaScript
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^\\d{1,3}(\\.\\d{1,3}){3}(:\\d+)?$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "^[^~.]{1,6}~\\d+(?:\\.[^~.]{0,3})?$",
    dialect = JavaScript
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "^[^~.]{1,6}~\\d+(?:\\.[^~.]{0,3})?$",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "^ {4}at (?:(\\S.*?)\\s\\()?(.+?):(\\d+)(?::(\\d+))?\\)?",
    dialect = JavaScript
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "^ {4}at (?:(\\S.*?)\\s\\()?(.+?):(\\d+)(?::(\\d+))?\\)?",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "^(#.*(\\r?\\n))*?#\\s+yarn\\s+lockfile\\s+v1\\r?\\n",
    dialect = JavaScript
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "^(#.*(\\r?\\n))*?#\\s+yarn\\s+lockfile\\s+v1\\r?\\n",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "^(?:[\\sv=]*?)((0|[1-9]\\d*)\\.(0|[1-9]\\d*)\\.(0|[1-9]\\d*)(?:-((?:0|[1-9]\\d*|\\d*[a-zA-Z-][0-9a-zA-Z-]*)(?:\\.(?:0|[1-9]\\d*|\\d*[a-zA-Z-][0-9a-zA-Z-]*))*))?(?:\\+([0-9a-zA-Z-]+(?:\\.[0-9a-zA-Z-]+)*))?)(?:\\s*)$",
    dialect = JavaScript
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "^(?:[\\sv=]*?)((0|[1-9]\\d*)\\.(0|[1-9]\\d*)\\.(0|[1-9]\\d*)(?:-((?:0|[1-9]\\d*|\\d*[a-zA-Z-][0-9a-zA-Z-]*)(?:\\.(?:0|[1-9]\\d*|\\d*[a-zA-Z-][0-9a-zA-Z-]*))*))?(?:\\+([0-9a-zA-Z-]+(?:\\.[0-9a-zA-Z-]+)*))?)(?:\\s*)$",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "^\\s*(\\d*\\.?\\d+)\\s*,\\s*(\\d*\\.?\\d+)\\%\\s*,\\s*(\\d*\\.?\\d+)\\%\\s*(?:,\\s*(\\d*\\.?\\d+)\\s*)?$",
    dialect = JavaScript
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "^\\s*(\\d*\\.?\\d+)\\s*,\\s*(\\d*\\.?\\d+)\\%\\s*,\\s*(\\d*\\.?\\d+)\\%\\s*(?:,\\s*(\\d*\\.?\\d+)\\s*)?$",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "^\\s*(webpack[A-Z][A-Za-z]+)\\s*:\\s*(true|false|null|-?\\d+(?:\\.\\d+)?)\\s*$",
    dialect = JavaScript
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "^\\s*(webpack[A-Z][A-Za-z]+)\\s*:\\s*(true|false|null|-?\\d+(?:\\.\\d+)?)\\s*$",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "^\\s*(\\/\\*\\*?(.|\\r?\\n)*?\\*\\/)",
    dialect = JavaScript
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "^\\s*(\\/\\*\\*?(.|\\r?\\n)*?\\*\\/)",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "^\\s*(\\d+)\\s*,\\s*(\\d+)\\s*,\\s*(\\d+)\\s*(?:,\\s*(\\d*\\.?\\d+)\\s*)?$",
    dialect = JavaScript
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "^\\s*(\\d+)\\s*,\\s*(\\d+)\\s*,\\s*(\\d+)\\s*(?:,\\s*(\\d*\\.?\\d+)\\s*)?$",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "^\\s*(\\d+)\\%\\s*,\\s*(\\d+)\\%\\s*,\\s*(\\d+)\\%\\s*(?:,\\s*(\\d*\\.?\\d+)\\s*)?$",
    dialect = JavaScript
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "^\\s*(\\d+)\\%\\s*,\\s*(\\d+)\\%\\s*,\\s*(\\d+)\\%\\s*(?:,\\s*(\\d*\\.?\\d+)\\s*)?$",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "^\\s*(?:function *)*create\\d*\\((.*?)\\)",
    dialect = JavaScript
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "^\\s*(?:function *)*create\\d*\\((.*?)\\)",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "^\\s*(highp|mediump|lowp)?\\s*([a-z_0-9]+)\\s*([a-z_0-9]+)?\\s*\\(([\\s\\S]*?)\\)",
    dialect = JavaScript
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "^\\s*(highp|mediump|lowp)?\\s*([a-z_0-9]+)\\s*([a-z_0-9]+)?\\s*\\(([\\s\\S]*?)\\)",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "^\\s*(?:export\\s+)?([\\w.-]+)(?:\\s*=\\s*?|:\\s+?)(\\s*'(?:\\\\'|[^'])*'|\\s*\"(?:\\\\\"|[^\"])*\"|\\s*`(?:\\\\`|[^`])*`|[^#\\r\\n]+)?\\s*(?:#.*)?$",
    dialect = JavaScript
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "^\\s*(?:export\\s+)?([\\w.-]+)(?:\\s*=\\s*?|:\\s+?)(\\s*'(?:\\\\'|[^'])*'|\\s*\"(?:\\\\\"|[^\"])*\"|\\s*`(?:\\\\`|[^`])*`|[^#\\r\\n]+)?\\s*(?:#.*)?$",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^\\s*(?:#[^\\n\\r]*)?$", dialect = JavaScript);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^\\s*(?:#[^\\n\\r]*)?$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "^\\s*at (.*?) ?\\(((?:file|https?|blob|chrome-extension|native|eval|webpack|<anonymous>|\\/|[a-z]:\\\\|\\\\\\\\).*?)(?::(\\d+))?(?::(\\d+))?\\)?\\s*$",
    dialect = JavaScript
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "^\\s*at (.*?) ?\\(((?:file|https?|blob|chrome-extension|native|eval|webpack|<anonymous>|\\/|[a-z]:\\\\|\\\\\\\\).*?)(?::(\\d+))?(?::(\\d+))?\\)?\\s*$",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "^[^?]*\\.(?:tar\\.gz|tgz)(?:::.*)?$",
    dialect = JavaScript
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "^[^?]*\\.(?:tar\\.gz|tgz)(?:::.*)?$",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 10099usize,
        id: "670fd0af45ddc730",
        pattern: "^(application\\/json|application\\/.*?\\+json|text\\/(x-)?json)(;\\s*charset=.*)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/mimeType.ts",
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
        index: 10100usize,
        id: "d47b8338339fb8fe",
        pattern: "^(application\\/xml|application\\/.*?\\+xml|text\\/xml)(;\\s*charset=.*)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/mimeType.ts",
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
        index: 8989usize,
        id: "952927c49514ba27",
        pattern: "^(>=|[~^]|)(0|[1-9]\\d*)\\.(0|[1-9]\\d*)\\.(0|[1-9]\\d*)(-(0|[1-9]\\d*|\\d*[a-zA-Z-][0-9a-zA-Z-]*)(\\.(0|[1-9]\\d*|\\d*[a-zA-Z-][0-9a-zA-Z-]*))*)?(\\+[0-9a-zA-Z-]+(\\.[0-9a-zA-Z-]+)*)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/plugin-version/sources/versionUtils.ts",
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
        index: 11573usize,
        id: "ba2c34480623f4bd",
        pattern: "^[a-zA-Z][a-zA-Z0-9]*(-[a-zA-Z0-9.\\-_\\u00B7\\u00C0-\\u00D6\\u00D8-\\u00F6\\u00F8-\\u037D\\u037F-\\u1FFF\\u200C-\\u200D\\u203F-\\u2040\\u2070-\\u218F\\u2C00-\\u2FEF\\u3001-\\uD7FF\\uF900-\\uFDCF\\uFDF0-\\uFFFD\\u{10000}-\\u{EFFFF}]*)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/utils.js",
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
        index: 11162usize,
        id: "270a2fad9b29d467",
        pattern: "^[A-Z]\\w*(?:\\.[A-Z]\\w*)*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro-prism/src/plugin.ts",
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
        index: 11677usize,
        id: "f4a192362bb3a689",
        pattern: "^[jt]sconfig\\.(.+\\.)?json$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/TypeScript/blob/5739027c9a7df24e27123f453a50c011b37717b6/packages/vscode-typescript/src/util.ts",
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
        index: 9805usize,
        id: "09ea2b5276d34244",
        pattern: "^([^\\S\\n\\r]*[\\n\\r])+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-handlebars/printer-glimmer.js",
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
        index: 11351usize,
        id: "d35e7b08f7cf3b9a",
        pattern: "^[^/@#:.]+(?:\\.[^/@#:.]+)+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/sharing/utils.js",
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
        index: 11338usize,
        id: "581b1e7881016bec",
        pattern: "^[^-]+(-rc\\.[0-9]+)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-core/sources/miscUtils.ts",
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
        index: 11961usize,
        id: "80d977b4c34f2915",
        pattern: "^\\d+(,\\s*\\d*)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/tooling/generate-css-data.js",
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
        index: 11964usize,
        id: "730f7afce28f5d8a",
        pattern: "^\\d+(?:\\.\\d+){0,3}$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/puppeteer/puppeteer/blob/18d58ff50af8075115c1c15916c97c16fac45796/packages/browsers/src/browser-data/chrome.ts",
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
        index: 11976usize,
        id: "7738f180c5cd572c",
        pattern: "^\\d+\\.\\d+\\.\\d+(-\\d+)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/rollup/rollup/blob/34b8b924c815ec9413d7821f6fd54cc615584a51/scripts/postpublish.js",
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
        index: 11978usize,
        id: "198691eaa5c59988",
        pattern: "^\\d+\\.\\d+\\.\\d+(?:-[\\w.-]+)?(?:\\+[\\w.-]+)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/pnpm/artifacts/verify-binary.mjs",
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
        index: 12279usize,
        id: "1dc23e8dce5d6975",
        pattern: "^\\s+at(?:.*[/\\\\])?(?:@jest[/\\\\][^/\\\\]+|[^/\\\\]*jest[^/\\\\]*)[/\\\\](?:build|node_modules)[/\\\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/jest-message-util/src/index.ts",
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
        index: 12307usize,
        id: "405504fcf725f3ad",
        pattern: "^\\w+-loader(?:\\?\\S*)?!",
        engine: "ECMAScript RegExp",
        url: "https://github.com/parcel-bundler/parcel/blob/59484858a1a0bcbb71f74088956bb437a2db6505/packages/resolvers/default/src/DefaultResolver.js",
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
        index: 9223usize,
        id: "afde747846c77466",
        pattern: "^(?:\\s*\\/\\/[^\\r\\n]*|\\s*\\/\\*[\\s\\S]*?\\*\\/|\\s*)+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/nodes/parsers/GLSLNodeFunction.js",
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
        index: 11989usize,
        id: "971f6e75bef1c878",
        pattern: "^\\d{1,3}(\\.\\d{1,3}){3}(:\\d+)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/dashboard/src/dashboard.tsx",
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
        index: 11407usize,
        id: "b9efa217af4a9619",
        pattern: "^[^~.]{1,6}~\\d+(?:\\.[^~.]{0,3})?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/server/middlewares/static.ts",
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
        index: 8607usize,
        id: "482d92343f582a5f",
        pattern: "^ {4}at (?:(\\S.*?)\\s\\()?(.+?):(\\d+)(?::(\\d+))?\\)?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/ssr/ssrStacktrace.ts",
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
        index: 8741usize,
        id: "0ec690be19a5b14e",
        pattern: "^(#.*(\\r?\\n))*?#\\s+yarn\\s+lockfile\\s+v1\\r?\\n",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-parsers/sources/syml.ts",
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
        index: 9145usize,
        id: "6c337db2dd1f1f3c",
        pattern: "^(?:[\\sv=]*?)((0|[1-9]\\d*)\\.(0|[1-9]\\d*)\\.(0|[1-9]\\d*)(?:-((?:0|[1-9]\\d*|\\d*[a-zA-Z-][0-9a-zA-Z-]*)(?:\\.(?:0|[1-9]\\d*|\\d*[a-zA-Z-][0-9a-zA-Z-]*))*))?(?:\\+([0-9a-zA-Z-]+(?:\\.[0-9a-zA-Z-]+)*))?)(?:\\s*)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-core/sources/semverUtils.ts",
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
        index: 12095usize,
        id: "e651e33371a38072",
        pattern: "^\\s*(\\d*\\.?\\d+)\\s*,\\s*(\\d*\\.?\\d+)\\%\\s*,\\s*(\\d*\\.?\\d+)\\%\\s*(?:,\\s*(\\d*\\.?\\d+)\\s*)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/math/Color.js",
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
        index: 12121usize,
        id: "0178d08cb9194cc0",
        pattern: "^\\s*(webpack[A-Z][A-Za-z]+)\\s*:\\s*(true|false|null|-?\\d+(?:\\.\\d+)?)\\s*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/util/magicComment.js",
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
        index: 12091usize,
        id: "0bb3a26a69283c41",
        pattern: "^\\s*(\\/\\*\\*?(.|\\r?\\n)*?\\*\\/)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/jest-docblock/src/index.ts",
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
        index: 12099usize,
        id: "4e1d1f529f7ae139",
        pattern: "^\\s*(\\d+)\\s*,\\s*(\\d+)\\s*,\\s*(\\d+)\\s*(?:,\\s*(\\d*\\.?\\d+)\\s*)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/math/Color.js",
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
        index: 12097usize,
        id: "a7cbc7c940654a14",
        pattern: "^\\s*(\\d+)\\%\\s*,\\s*(\\d+)\\%\\s*,\\s*(\\d+)\\%\\s*(?:,\\s*(\\d*\\.?\\d+)\\s*)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/math/Color.js",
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
        index: 12064usize,
        id: "47c5b56aa55e9c87",
        pattern: "^\\s*(?:function *)*create\\d*\\((.*?)\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/manual/resources/threejs-primitives.js",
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
        index: 12111usize,
        id: "38a0ece5f6270d28",
        pattern: "^\\s*(highp|mediump|lowp)?\\s*([a-z_0-9]+)\\s*([a-z_0-9]+)?\\s*\\(([\\s\\S]*?)\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/nodes/parsers/GLSLNodeFunction.js",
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
        index: 12063usize,
        id: "5ae261ad030d1e18",
        pattern: "^\\s*(?:export\\s+)?([\\w.-]+)(?:\\s*=\\s*?|:\\s+?)(\\s*'(?:\\\\'|[^'])*'|\\s*\"(?:\\\\\"|[^\"])*\"|\\s*`(?:\\\\`|[^`])*`|[^#\\r\\n]+)?\\s*(?:#.*)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/DotenvPlugin.js",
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
        index: 12051usize,
        id: "585c57501d4b2a72",
        pattern: "^\\s*(?:#[^\\n\\r]*)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-js/embed/graphql.js",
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
        index: 12216usize,
        id: "b7b56da4001f6908",
        pattern: "^\\s*at (.*?) ?\\(((?:file|https?|blob|chrome-extension|native|eval|webpack|<anonymous>|\\/|[a-z]:\\\\|\\\\\\\\).*?)(?::(\\d+))?(?::(\\d+))?\\)?\\s*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-core/sources/nodeUtils.ts",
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
        index: 11372usize,
        id: "5f8e34d298c58412",
        pattern: "^[^?]*\\.(?:tar\\.gz|tgz)(?:::.*)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/plugin-file/sources/constants.ts",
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
    fn setup_native_670fd0af45ddc730(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_670FD0AF45DDC730,
        GROUP_NAME,
        "count_javascript_application_json_application_670fd0af45ddc730"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_670fd0af45ddc730)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_670fd0af45ddc730)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_670fd0af45ddc730)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_670fd0af45ddc730)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_670fd0af45ddc730)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_670fd0af45ddc730)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_670fd0af45ddc730)]
    #[bench::zero_run(args = (7usize), setup = setup_native_670fd0af45ddc730)]
    #[bench::space_run(args = (8usize), setup = setup_native_670fd0af45ddc730)]
    #[bench::newline_run(args = (9usize), setup = setup_native_670fd0af45ddc730)]
    #[bench::alternating(args = (10usize), setup = setup_native_670fd0af45ddc730)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_670fd0af45ddc730)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_670fd0af45ddc730)]
    fn native_670fd0af45ddc730(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_670fd0af45ddc730"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_670fd0af45ddc730(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_670FD0AF45DDC730,
        GROUP_NAME,
        "count_rust_application_json_application_670fd0af45ddc730"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_670fd0af45ddc730)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_670fd0af45ddc730)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_670fd0af45ddc730)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_670fd0af45ddc730)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_670fd0af45ddc730)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_670fd0af45ddc730)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_670fd0af45ddc730)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_670fd0af45ddc730)]
    #[bench::space_run(args = (8usize), setup = setup_rust_670fd0af45ddc730)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_670fd0af45ddc730)]
    #[bench::alternating(args = (10usize), setup = setup_rust_670fd0af45ddc730)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_670fd0af45ddc730)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_670fd0af45ddc730)]
    fn rust_670fd0af45ddc730(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_670fd0af45ddc730"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_670fd0af45ddc730(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_670FD0AF45DDC730,
        GROUP_NAME,
        "count_rust_application_json_application_670fd0af45ddc730"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_670fd0af45ddc730)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_670fd0af45ddc730)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_670fd0af45ddc730)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_670fd0af45ddc730)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_670fd0af45ddc730)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_670fd0af45ddc730)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_670fd0af45ddc730)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_670fd0af45ddc730)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_670fd0af45ddc730)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_670fd0af45ddc730)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_670fd0af45ddc730)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_670fd0af45ddc730)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_670fd0af45ddc730)]
    fn reference_670fd0af45ddc730(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_670fd0af45ddc730"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d47b8338339fb8fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D47B8338339FB8FE,
        GROUP_NAME,
        "count_javascript_application_xml_application_d47b8338339fb8fe"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d47b8338339fb8fe)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d47b8338339fb8fe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d47b8338339fb8fe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d47b8338339fb8fe)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d47b8338339fb8fe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d47b8338339fb8fe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d47b8338339fb8fe)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d47b8338339fb8fe)]
    #[bench::space_run(args = (8usize), setup = setup_native_d47b8338339fb8fe)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d47b8338339fb8fe)]
    #[bench::alternating(args = (10usize), setup = setup_native_d47b8338339fb8fe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d47b8338339fb8fe)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d47b8338339fb8fe)]
    fn native_d47b8338339fb8fe(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d47b8338339fb8fe"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d47b8338339fb8fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D47B8338339FB8FE,
        GROUP_NAME,
        "count_rust_application_xml_application_d47b8338339fb8fe"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d47b8338339fb8fe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d47b8338339fb8fe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d47b8338339fb8fe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d47b8338339fb8fe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d47b8338339fb8fe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d47b8338339fb8fe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d47b8338339fb8fe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d47b8338339fb8fe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d47b8338339fb8fe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d47b8338339fb8fe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d47b8338339fb8fe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d47b8338339fb8fe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d47b8338339fb8fe)]
    fn rust_d47b8338339fb8fe(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d47b8338339fb8fe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d47b8338339fb8fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D47B8338339FB8FE,
        GROUP_NAME,
        "count_rust_application_xml_application_d47b8338339fb8fe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d47b8338339fb8fe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d47b8338339fb8fe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d47b8338339fb8fe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d47b8338339fb8fe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d47b8338339fb8fe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d47b8338339fb8fe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d47b8338339fb8fe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d47b8338339fb8fe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d47b8338339fb8fe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d47b8338339fb8fe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d47b8338339fb8fe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d47b8338339fb8fe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d47b8338339fb8fe)]
    fn reference_d47b8338339fb8fe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d47b8338339fb8fe"
        );
        std::hint::black_box(result)
    }
    fn setup_native_952927c49514ba27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_952927C49514BA27,
        GROUP_NAME,
        "count_javascript_0_1_9_d_952927c49514ba27"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_952927c49514ba27)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_952927c49514ba27)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_952927c49514ba27)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_952927c49514ba27)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_952927c49514ba27)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_952927c49514ba27)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_952927c49514ba27)]
    #[bench::zero_run(args = (7usize), setup = setup_native_952927c49514ba27)]
    #[bench::space_run(args = (8usize), setup = setup_native_952927c49514ba27)]
    #[bench::newline_run(args = (9usize), setup = setup_native_952927c49514ba27)]
    #[bench::alternating(args = (10usize), setup = setup_native_952927c49514ba27)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_952927c49514ba27)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_952927c49514ba27)]
    fn native_952927c49514ba27(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_952927c49514ba27"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_952927c49514ba27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_952927C49514BA27,
        GROUP_NAME,
        "count_rust_0_1_9_d_952927c49514ba27"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_952927c49514ba27)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_952927c49514ba27)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_952927c49514ba27)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_952927c49514ba27)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_952927c49514ba27)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_952927c49514ba27)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_952927c49514ba27)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_952927c49514ba27)]
    #[bench::space_run(args = (8usize), setup = setup_rust_952927c49514ba27)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_952927c49514ba27)]
    #[bench::alternating(args = (10usize), setup = setup_rust_952927c49514ba27)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_952927c49514ba27)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_952927c49514ba27)]
    fn rust_952927c49514ba27(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_952927c49514ba27"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_952927c49514ba27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_952927C49514BA27,
        GROUP_NAME,
        "count_rust_0_1_9_d_952927c49514ba27"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_952927c49514ba27)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_952927c49514ba27)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_952927c49514ba27)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_952927c49514ba27)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_952927c49514ba27)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_952927c49514ba27)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_952927c49514ba27)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_952927c49514ba27)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_952927c49514ba27)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_952927c49514ba27)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_952927c49514ba27)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_952927c49514ba27)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_952927c49514ba27)]
    fn reference_952927c49514ba27(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_952927c49514ba27"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ba2c34480623f4bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BA2C34480623F4BD,
        GROUP_NAME,
        "count_rust_a_za_z_a_ba2c34480623f4bd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ba2c34480623f4bd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ba2c34480623f4bd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ba2c34480623f4bd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ba2c34480623f4bd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ba2c34480623f4bd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ba2c34480623f4bd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ba2c34480623f4bd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ba2c34480623f4bd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ba2c34480623f4bd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ba2c34480623f4bd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ba2c34480623f4bd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ba2c34480623f4bd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ba2c34480623f4bd)]
    fn rust_ba2c34480623f4bd(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ba2c34480623f4bd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ba2c34480623f4bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BA2C34480623F4BD,
        GROUP_NAME,
        "count_rust_a_za_z_a_ba2c34480623f4bd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ba2c34480623f4bd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ba2c34480623f4bd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ba2c34480623f4bd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ba2c34480623f4bd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ba2c34480623f4bd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ba2c34480623f4bd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ba2c34480623f4bd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ba2c34480623f4bd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ba2c34480623f4bd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ba2c34480623f4bd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ba2c34480623f4bd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ba2c34480623f4bd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ba2c34480623f4bd)]
    fn reference_ba2c34480623f4bd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ba2c34480623f4bd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_270a2fad9b29d467(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_270A2FAD9B29D467,
        GROUP_NAME,
        "count_javascript_a_z_w_a_270a2fad9b29d467"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_270a2fad9b29d467)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_270a2fad9b29d467)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_270a2fad9b29d467)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_270a2fad9b29d467)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_270a2fad9b29d467)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_270a2fad9b29d467)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_270a2fad9b29d467)]
    #[bench::zero_run(args = (7usize), setup = setup_native_270a2fad9b29d467)]
    #[bench::space_run(args = (8usize), setup = setup_native_270a2fad9b29d467)]
    #[bench::newline_run(args = (9usize), setup = setup_native_270a2fad9b29d467)]
    #[bench::alternating(args = (10usize), setup = setup_native_270a2fad9b29d467)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_270a2fad9b29d467)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_270a2fad9b29d467)]
    fn native_270a2fad9b29d467(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_270a2fad9b29d467"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_270a2fad9b29d467(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_270A2FAD9B29D467,
        GROUP_NAME,
        "count_rust_a_z_w_a_270a2fad9b29d467"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_270a2fad9b29d467)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_270a2fad9b29d467)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_270a2fad9b29d467)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_270a2fad9b29d467)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_270a2fad9b29d467)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_270a2fad9b29d467)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_270a2fad9b29d467)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_270a2fad9b29d467)]
    #[bench::space_run(args = (8usize), setup = setup_rust_270a2fad9b29d467)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_270a2fad9b29d467)]
    #[bench::alternating(args = (10usize), setup = setup_rust_270a2fad9b29d467)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_270a2fad9b29d467)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_270a2fad9b29d467)]
    fn rust_270a2fad9b29d467(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_270a2fad9b29d467"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_270a2fad9b29d467(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_270A2FAD9B29D467,
        GROUP_NAME,
        "count_rust_a_z_w_a_270a2fad9b29d467"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_270a2fad9b29d467)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_270a2fad9b29d467)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_270a2fad9b29d467)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_270a2fad9b29d467)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_270a2fad9b29d467)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_270a2fad9b29d467)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_270a2fad9b29d467)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_270a2fad9b29d467)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_270a2fad9b29d467)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_270a2fad9b29d467)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_270a2fad9b29d467)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_270a2fad9b29d467)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_270a2fad9b29d467)]
    fn reference_270a2fad9b29d467(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_270a2fad9b29d467"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f4a192362bb3a689(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F4A192362BB3A689,
        GROUP_NAME,
        "count_javascript_jt_sconfig_json_f4a192362bb3a689"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f4a192362bb3a689)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f4a192362bb3a689)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f4a192362bb3a689)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f4a192362bb3a689)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f4a192362bb3a689)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f4a192362bb3a689)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f4a192362bb3a689)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f4a192362bb3a689)]
    #[bench::space_run(args = (8usize), setup = setup_native_f4a192362bb3a689)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f4a192362bb3a689)]
    #[bench::alternating(args = (10usize), setup = setup_native_f4a192362bb3a689)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f4a192362bb3a689)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f4a192362bb3a689)]
    fn native_f4a192362bb3a689(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f4a192362bb3a689"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f4a192362bb3a689(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F4A192362BB3A689,
        GROUP_NAME,
        "count_rust_jt_sconfig_json_f4a192362bb3a689"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f4a192362bb3a689)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f4a192362bb3a689)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f4a192362bb3a689)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f4a192362bb3a689)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f4a192362bb3a689)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f4a192362bb3a689)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f4a192362bb3a689)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f4a192362bb3a689)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f4a192362bb3a689)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f4a192362bb3a689)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f4a192362bb3a689)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f4a192362bb3a689)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f4a192362bb3a689)]
    fn rust_f4a192362bb3a689(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f4a192362bb3a689"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f4a192362bb3a689(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F4A192362BB3A689,
        GROUP_NAME,
        "count_rust_jt_sconfig_json_f4a192362bb3a689"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f4a192362bb3a689)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f4a192362bb3a689)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f4a192362bb3a689)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f4a192362bb3a689)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f4a192362bb3a689)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f4a192362bb3a689)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f4a192362bb3a689)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f4a192362bb3a689)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f4a192362bb3a689)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f4a192362bb3a689)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f4a192362bb3a689)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f4a192362bb3a689)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f4a192362bb3a689)]
    fn reference_f4a192362bb3a689(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f4a192362bb3a689"
        );
        std::hint::black_box(result)
    }
    fn setup_native_09ea2b5276d34244(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_09EA2B5276D34244,
        GROUP_NAME,
        "count_javascript_s_n_r_n_09ea2b5276d34244"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_09ea2b5276d34244)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_09ea2b5276d34244)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_09ea2b5276d34244)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_09ea2b5276d34244)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_09ea2b5276d34244)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_09ea2b5276d34244)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_09ea2b5276d34244)]
    #[bench::zero_run(args = (7usize), setup = setup_native_09ea2b5276d34244)]
    #[bench::space_run(args = (8usize), setup = setup_native_09ea2b5276d34244)]
    #[bench::newline_run(args = (9usize), setup = setup_native_09ea2b5276d34244)]
    #[bench::alternating(args = (10usize), setup = setup_native_09ea2b5276d34244)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_09ea2b5276d34244)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_09ea2b5276d34244)]
    fn native_09ea2b5276d34244(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_09ea2b5276d34244"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_09ea2b5276d34244(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_09EA2B5276D34244,
        GROUP_NAME,
        "count_rust_s_n_r_n_09ea2b5276d34244"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_09ea2b5276d34244)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_09ea2b5276d34244)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_09ea2b5276d34244)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_09ea2b5276d34244)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_09ea2b5276d34244)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_09ea2b5276d34244)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_09ea2b5276d34244)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_09ea2b5276d34244)]
    #[bench::space_run(args = (8usize), setup = setup_rust_09ea2b5276d34244)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_09ea2b5276d34244)]
    #[bench::alternating(args = (10usize), setup = setup_rust_09ea2b5276d34244)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_09ea2b5276d34244)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_09ea2b5276d34244)]
    fn rust_09ea2b5276d34244(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_09ea2b5276d34244"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_09ea2b5276d34244(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_09EA2B5276D34244,
        GROUP_NAME,
        "count_rust_s_n_r_n_09ea2b5276d34244"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_09ea2b5276d34244)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_09ea2b5276d34244)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_09ea2b5276d34244)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_09ea2b5276d34244)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_09ea2b5276d34244)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_09ea2b5276d34244)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_09ea2b5276d34244)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_09ea2b5276d34244)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_09ea2b5276d34244)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_09ea2b5276d34244)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_09ea2b5276d34244)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_09ea2b5276d34244)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_09ea2b5276d34244)]
    fn reference_09ea2b5276d34244(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_09ea2b5276d34244"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d35e7b08f7cf3b9a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D35E7B08F7CF3B9A,
        GROUP_NAME,
        "count_rust_pattern_d35e7b08f7cf3b9a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d35e7b08f7cf3b9a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d35e7b08f7cf3b9a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d35e7b08f7cf3b9a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d35e7b08f7cf3b9a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d35e7b08f7cf3b9a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d35e7b08f7cf3b9a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d35e7b08f7cf3b9a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d35e7b08f7cf3b9a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d35e7b08f7cf3b9a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d35e7b08f7cf3b9a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d35e7b08f7cf3b9a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d35e7b08f7cf3b9a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d35e7b08f7cf3b9a)]
    fn rust_d35e7b08f7cf3b9a(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d35e7b08f7cf3b9a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d35e7b08f7cf3b9a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D35E7B08F7CF3B9A,
        GROUP_NAME,
        "count_rust_pattern_d35e7b08f7cf3b9a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d35e7b08f7cf3b9a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d35e7b08f7cf3b9a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d35e7b08f7cf3b9a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d35e7b08f7cf3b9a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d35e7b08f7cf3b9a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d35e7b08f7cf3b9a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d35e7b08f7cf3b9a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d35e7b08f7cf3b9a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d35e7b08f7cf3b9a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d35e7b08f7cf3b9a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d35e7b08f7cf3b9a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d35e7b08f7cf3b9a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d35e7b08f7cf3b9a)]
    fn reference_d35e7b08f7cf3b9a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d35e7b08f7cf3b9a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_581b1e7881016bec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_581B1E7881016BEC,
        GROUP_NAME,
        "count_rust_rc_0_9_581b1e7881016bec"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_581b1e7881016bec)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_581b1e7881016bec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_581b1e7881016bec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_581b1e7881016bec)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_581b1e7881016bec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_581b1e7881016bec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_581b1e7881016bec)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_581b1e7881016bec)]
    #[bench::space_run(args = (8usize), setup = setup_rust_581b1e7881016bec)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_581b1e7881016bec)]
    #[bench::alternating(args = (10usize), setup = setup_rust_581b1e7881016bec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_581b1e7881016bec)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_581b1e7881016bec)]
    fn rust_581b1e7881016bec(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_581b1e7881016bec"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_581b1e7881016bec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_581B1E7881016BEC,
        GROUP_NAME,
        "count_rust_rc_0_9_581b1e7881016bec"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_581b1e7881016bec)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_581b1e7881016bec)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_581b1e7881016bec)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_581b1e7881016bec)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_581b1e7881016bec)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_581b1e7881016bec)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_581b1e7881016bec)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_581b1e7881016bec)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_581b1e7881016bec)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_581b1e7881016bec)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_581b1e7881016bec)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_581b1e7881016bec)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_581b1e7881016bec)]
    fn reference_581b1e7881016bec(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_581b1e7881016bec"
        );
        std::hint::black_box(result)
    }
    fn setup_native_80d977b4c34f2915(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_80D977B4C34F2915,
        GROUP_NAME,
        "count_javascript_d_s_d_80d977b4c34f2915"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_80d977b4c34f2915)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_80d977b4c34f2915)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_80d977b4c34f2915)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_80d977b4c34f2915)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_80d977b4c34f2915)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_80d977b4c34f2915)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_80d977b4c34f2915)]
    #[bench::zero_run(args = (7usize), setup = setup_native_80d977b4c34f2915)]
    #[bench::space_run(args = (8usize), setup = setup_native_80d977b4c34f2915)]
    #[bench::newline_run(args = (9usize), setup = setup_native_80d977b4c34f2915)]
    #[bench::alternating(args = (10usize), setup = setup_native_80d977b4c34f2915)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_80d977b4c34f2915)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_80d977b4c34f2915)]
    fn native_80d977b4c34f2915(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_80d977b4c34f2915"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_80d977b4c34f2915(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_80D977B4C34F2915, GROUP_NAME, "count_rust_d_s_d_80d977b4c34f2915")]
    #[bench::empty(args = (0usize), setup = setup_rust_80d977b4c34f2915)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_80d977b4c34f2915)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_80d977b4c34f2915)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_80d977b4c34f2915)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_80d977b4c34f2915)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_80d977b4c34f2915)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_80d977b4c34f2915)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_80d977b4c34f2915)]
    #[bench::space_run(args = (8usize), setup = setup_rust_80d977b4c34f2915)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_80d977b4c34f2915)]
    #[bench::alternating(args = (10usize), setup = setup_rust_80d977b4c34f2915)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_80d977b4c34f2915)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_80d977b4c34f2915)]
    fn rust_80d977b4c34f2915(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_80d977b4c34f2915"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_80d977b4c34f2915(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_80D977B4C34F2915,
        GROUP_NAME,
        "count_rust_d_s_d_80d977b4c34f2915"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_80d977b4c34f2915)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_80d977b4c34f2915)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_80d977b4c34f2915)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_80d977b4c34f2915)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_80d977b4c34f2915)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_80d977b4c34f2915)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_80d977b4c34f2915)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_80d977b4c34f2915)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_80d977b4c34f2915)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_80d977b4c34f2915)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_80d977b4c34f2915)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_80d977b4c34f2915)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_80d977b4c34f2915)]
    fn reference_80d977b4c34f2915(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_80d977b4c34f2915"
        );
        std::hint::black_box(result)
    }
    fn setup_native_730f7afce28f5d8a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_730F7AFCE28F5D8A,
        GROUP_NAME,
        "count_javascript_d_d_0_3_730f7afce28f5d8a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_730f7afce28f5d8a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_730f7afce28f5d8a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_730f7afce28f5d8a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_730f7afce28f5d8a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_730f7afce28f5d8a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_730f7afce28f5d8a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_730f7afce28f5d8a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_730f7afce28f5d8a)]
    #[bench::space_run(args = (8usize), setup = setup_native_730f7afce28f5d8a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_730f7afce28f5d8a)]
    #[bench::alternating(args = (10usize), setup = setup_native_730f7afce28f5d8a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_730f7afce28f5d8a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_730f7afce28f5d8a)]
    fn native_730f7afce28f5d8a(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_730f7afce28f5d8a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_730f7afce28f5d8a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_730F7AFCE28F5D8A,
        GROUP_NAME,
        "count_rust_d_d_0_3_730f7afce28f5d8a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_730f7afce28f5d8a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_730f7afce28f5d8a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_730f7afce28f5d8a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_730f7afce28f5d8a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_730f7afce28f5d8a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_730f7afce28f5d8a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_730f7afce28f5d8a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_730f7afce28f5d8a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_730f7afce28f5d8a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_730f7afce28f5d8a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_730f7afce28f5d8a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_730f7afce28f5d8a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_730f7afce28f5d8a)]
    fn rust_730f7afce28f5d8a(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_730f7afce28f5d8a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_730f7afce28f5d8a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_730F7AFCE28F5D8A,
        GROUP_NAME,
        "count_rust_d_d_0_3_730f7afce28f5d8a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_730f7afce28f5d8a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_730f7afce28f5d8a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_730f7afce28f5d8a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_730f7afce28f5d8a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_730f7afce28f5d8a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_730f7afce28f5d8a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_730f7afce28f5d8a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_730f7afce28f5d8a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_730f7afce28f5d8a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_730f7afce28f5d8a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_730f7afce28f5d8a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_730f7afce28f5d8a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_730f7afce28f5d8a)]
    fn reference_730f7afce28f5d8a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_730f7afce28f5d8a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7738f180c5cd572c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7738F180C5CD572C,
        GROUP_NAME,
        "count_javascript_d_d_d_d_7738f180c5cd572c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7738f180c5cd572c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7738f180c5cd572c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7738f180c5cd572c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7738f180c5cd572c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7738f180c5cd572c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7738f180c5cd572c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7738f180c5cd572c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7738f180c5cd572c)]
    #[bench::space_run(args = (8usize), setup = setup_native_7738f180c5cd572c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7738f180c5cd572c)]
    #[bench::alternating(args = (10usize), setup = setup_native_7738f180c5cd572c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7738f180c5cd572c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7738f180c5cd572c)]
    fn native_7738f180c5cd572c(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7738f180c5cd572c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7738f180c5cd572c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7738F180C5CD572C,
        GROUP_NAME,
        "count_rust_d_d_d_d_7738f180c5cd572c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7738f180c5cd572c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7738f180c5cd572c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7738f180c5cd572c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7738f180c5cd572c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7738f180c5cd572c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7738f180c5cd572c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7738f180c5cd572c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7738f180c5cd572c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7738f180c5cd572c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7738f180c5cd572c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7738f180c5cd572c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7738f180c5cd572c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7738f180c5cd572c)]
    fn rust_7738f180c5cd572c(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7738f180c5cd572c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7738f180c5cd572c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7738F180C5CD572C,
        GROUP_NAME,
        "count_rust_d_d_d_d_7738f180c5cd572c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7738f180c5cd572c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7738f180c5cd572c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7738f180c5cd572c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7738f180c5cd572c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7738f180c5cd572c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7738f180c5cd572c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7738f180c5cd572c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7738f180c5cd572c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7738f180c5cd572c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7738f180c5cd572c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7738f180c5cd572c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7738f180c5cd572c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7738f180c5cd572c)]
    fn reference_7738f180c5cd572c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7738f180c5cd572c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_198691eaa5c59988(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_198691EAA5C59988,
        GROUP_NAME,
        "count_javascript_d_d_d_w_198691eaa5c59988"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_198691eaa5c59988)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_198691eaa5c59988)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_198691eaa5c59988)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_198691eaa5c59988)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_198691eaa5c59988)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_198691eaa5c59988)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_198691eaa5c59988)]
    #[bench::zero_run(args = (7usize), setup = setup_native_198691eaa5c59988)]
    #[bench::space_run(args = (8usize), setup = setup_native_198691eaa5c59988)]
    #[bench::newline_run(args = (9usize), setup = setup_native_198691eaa5c59988)]
    #[bench::alternating(args = (10usize), setup = setup_native_198691eaa5c59988)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_198691eaa5c59988)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_198691eaa5c59988)]
    fn native_198691eaa5c59988(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_198691eaa5c59988"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_198691eaa5c59988(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_198691EAA5C59988,
        GROUP_NAME,
        "count_rust_d_d_d_w_198691eaa5c59988"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_198691eaa5c59988)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_198691eaa5c59988)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_198691eaa5c59988)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_198691eaa5c59988)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_198691eaa5c59988)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_198691eaa5c59988)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_198691eaa5c59988)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_198691eaa5c59988)]
    #[bench::space_run(args = (8usize), setup = setup_rust_198691eaa5c59988)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_198691eaa5c59988)]
    #[bench::alternating(args = (10usize), setup = setup_rust_198691eaa5c59988)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_198691eaa5c59988)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_198691eaa5c59988)]
    fn rust_198691eaa5c59988(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_198691eaa5c59988"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_198691eaa5c59988(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_198691EAA5C59988,
        GROUP_NAME,
        "count_rust_d_d_d_w_198691eaa5c59988"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_198691eaa5c59988)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_198691eaa5c59988)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_198691eaa5c59988)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_198691eaa5c59988)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_198691eaa5c59988)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_198691eaa5c59988)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_198691eaa5c59988)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_198691eaa5c59988)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_198691eaa5c59988)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_198691eaa5c59988)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_198691eaa5c59988)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_198691eaa5c59988)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_198691eaa5c59988)]
    fn reference_198691eaa5c59988(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_198691eaa5c59988"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1dc23e8dce5d6975(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1DC23E8DCE5D6975,
        GROUP_NAME,
        "count_javascript_s_at_jest_jest_1dc23e8dce5d6975"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1dc23e8dce5d6975)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1dc23e8dce5d6975)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1dc23e8dce5d6975)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1dc23e8dce5d6975)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1dc23e8dce5d6975)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1dc23e8dce5d6975)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1dc23e8dce5d6975)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1dc23e8dce5d6975)]
    #[bench::space_run(args = (8usize), setup = setup_native_1dc23e8dce5d6975)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1dc23e8dce5d6975)]
    #[bench::alternating(args = (10usize), setup = setup_native_1dc23e8dce5d6975)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1dc23e8dce5d6975)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1dc23e8dce5d6975)]
    fn native_1dc23e8dce5d6975(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1dc23e8dce5d6975"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1dc23e8dce5d6975(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1DC23E8DCE5D6975,
        GROUP_NAME,
        "count_rust_s_at_jest_jest_1dc23e8dce5d6975"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1dc23e8dce5d6975)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1dc23e8dce5d6975)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1dc23e8dce5d6975)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1dc23e8dce5d6975)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1dc23e8dce5d6975)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1dc23e8dce5d6975)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1dc23e8dce5d6975)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1dc23e8dce5d6975)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1dc23e8dce5d6975)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1dc23e8dce5d6975)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1dc23e8dce5d6975)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1dc23e8dce5d6975)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1dc23e8dce5d6975)]
    fn rust_1dc23e8dce5d6975(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1dc23e8dce5d6975"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1dc23e8dce5d6975(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1DC23E8DCE5D6975,
        GROUP_NAME,
        "count_rust_s_at_jest_jest_1dc23e8dce5d6975"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1dc23e8dce5d6975)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1dc23e8dce5d6975)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1dc23e8dce5d6975)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1dc23e8dce5d6975)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1dc23e8dce5d6975)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1dc23e8dce5d6975)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1dc23e8dce5d6975)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1dc23e8dce5d6975)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1dc23e8dce5d6975)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1dc23e8dce5d6975)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1dc23e8dce5d6975)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1dc23e8dce5d6975)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1dc23e8dce5d6975)]
    fn reference_1dc23e8dce5d6975(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1dc23e8dce5d6975"
        );
        std::hint::black_box(result)
    }
    fn setup_native_405504fcf725f3ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_405504FCF725F3AD,
        GROUP_NAME,
        "count_javascript_w_loader_s_405504fcf725f3ad"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_405504fcf725f3ad)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_405504fcf725f3ad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_405504fcf725f3ad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_405504fcf725f3ad)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_405504fcf725f3ad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_405504fcf725f3ad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_405504fcf725f3ad)]
    #[bench::zero_run(args = (7usize), setup = setup_native_405504fcf725f3ad)]
    #[bench::space_run(args = (8usize), setup = setup_native_405504fcf725f3ad)]
    #[bench::newline_run(args = (9usize), setup = setup_native_405504fcf725f3ad)]
    #[bench::alternating(args = (10usize), setup = setup_native_405504fcf725f3ad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_405504fcf725f3ad)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_405504fcf725f3ad)]
    fn native_405504fcf725f3ad(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_405504fcf725f3ad"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_405504fcf725f3ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_405504FCF725F3AD,
        GROUP_NAME,
        "count_rust_w_loader_s_405504fcf725f3ad"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_405504fcf725f3ad)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_405504fcf725f3ad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_405504fcf725f3ad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_405504fcf725f3ad)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_405504fcf725f3ad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_405504fcf725f3ad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_405504fcf725f3ad)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_405504fcf725f3ad)]
    #[bench::space_run(args = (8usize), setup = setup_rust_405504fcf725f3ad)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_405504fcf725f3ad)]
    #[bench::alternating(args = (10usize), setup = setup_rust_405504fcf725f3ad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_405504fcf725f3ad)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_405504fcf725f3ad)]
    fn rust_405504fcf725f3ad(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_405504fcf725f3ad"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_405504fcf725f3ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_405504FCF725F3AD,
        GROUP_NAME,
        "count_rust_w_loader_s_405504fcf725f3ad"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_405504fcf725f3ad)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_405504fcf725f3ad)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_405504fcf725f3ad)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_405504fcf725f3ad)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_405504fcf725f3ad)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_405504fcf725f3ad)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_405504fcf725f3ad)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_405504fcf725f3ad)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_405504fcf725f3ad)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_405504fcf725f3ad)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_405504fcf725f3ad)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_405504fcf725f3ad)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_405504fcf725f3ad)]
    fn reference_405504fcf725f3ad(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_405504fcf725f3ad"
        );
        std::hint::black_box(result)
    }
    fn setup_native_afde747846c77466(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AFDE747846C77466,
        GROUP_NAME,
        "count_javascript_s_r_n_s_afde747846c77466"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_afde747846c77466)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_afde747846c77466)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_afde747846c77466)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_afde747846c77466)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_afde747846c77466)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_afde747846c77466)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_afde747846c77466)]
    #[bench::zero_run(args = (7usize), setup = setup_native_afde747846c77466)]
    #[bench::space_run(args = (8usize), setup = setup_native_afde747846c77466)]
    #[bench::newline_run(args = (9usize), setup = setup_native_afde747846c77466)]
    #[bench::alternating(args = (10usize), setup = setup_native_afde747846c77466)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_afde747846c77466)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_afde747846c77466)]
    fn native_afde747846c77466(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_afde747846c77466"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_afde747846c77466(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AFDE747846C77466,
        GROUP_NAME,
        "count_rust_s_r_n_s_afde747846c77466"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_afde747846c77466)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_afde747846c77466)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_afde747846c77466)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_afde747846c77466)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_afde747846c77466)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_afde747846c77466)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_afde747846c77466)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_afde747846c77466)]
    #[bench::space_run(args = (8usize), setup = setup_rust_afde747846c77466)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_afde747846c77466)]
    #[bench::alternating(args = (10usize), setup = setup_rust_afde747846c77466)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_afde747846c77466)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_afde747846c77466)]
    fn rust_afde747846c77466(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_afde747846c77466"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_afde747846c77466(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AFDE747846C77466,
        GROUP_NAME,
        "count_rust_s_r_n_s_afde747846c77466"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_afde747846c77466)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_afde747846c77466)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_afde747846c77466)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_afde747846c77466)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_afde747846c77466)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_afde747846c77466)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_afde747846c77466)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_afde747846c77466)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_afde747846c77466)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_afde747846c77466)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_afde747846c77466)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_afde747846c77466)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_afde747846c77466)]
    fn reference_afde747846c77466(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_afde747846c77466"
        );
        std::hint::black_box(result)
    }
    fn setup_native_971f6e75bef1c878(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_971F6E75BEF1C878,
        GROUP_NAME,
        "count_javascript_d_1_3_d_971f6e75bef1c878"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_971f6e75bef1c878)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_971f6e75bef1c878)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_971f6e75bef1c878)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_971f6e75bef1c878)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_971f6e75bef1c878)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_971f6e75bef1c878)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_971f6e75bef1c878)]
    #[bench::zero_run(args = (7usize), setup = setup_native_971f6e75bef1c878)]
    #[bench::space_run(args = (8usize), setup = setup_native_971f6e75bef1c878)]
    #[bench::newline_run(args = (9usize), setup = setup_native_971f6e75bef1c878)]
    #[bench::alternating(args = (10usize), setup = setup_native_971f6e75bef1c878)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_971f6e75bef1c878)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_971f6e75bef1c878)]
    fn native_971f6e75bef1c878(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_971f6e75bef1c878"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_971f6e75bef1c878(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_971F6E75BEF1C878,
        GROUP_NAME,
        "count_rust_d_1_3_d_971f6e75bef1c878"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_971f6e75bef1c878)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_971f6e75bef1c878)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_971f6e75bef1c878)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_971f6e75bef1c878)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_971f6e75bef1c878)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_971f6e75bef1c878)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_971f6e75bef1c878)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_971f6e75bef1c878)]
    #[bench::space_run(args = (8usize), setup = setup_rust_971f6e75bef1c878)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_971f6e75bef1c878)]
    #[bench::alternating(args = (10usize), setup = setup_rust_971f6e75bef1c878)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_971f6e75bef1c878)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_971f6e75bef1c878)]
    fn rust_971f6e75bef1c878(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_971f6e75bef1c878"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_971f6e75bef1c878(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_971F6E75BEF1C878,
        GROUP_NAME,
        "count_rust_d_1_3_d_971f6e75bef1c878"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_971f6e75bef1c878)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_971f6e75bef1c878)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_971f6e75bef1c878)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_971f6e75bef1c878)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_971f6e75bef1c878)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_971f6e75bef1c878)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_971f6e75bef1c878)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_971f6e75bef1c878)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_971f6e75bef1c878)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_971f6e75bef1c878)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_971f6e75bef1c878)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_971f6e75bef1c878)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_971f6e75bef1c878)]
    fn reference_971f6e75bef1c878(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_971f6e75bef1c878"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b9efa217af4a9619(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B9EFA217AF4A9619,
        GROUP_NAME,
        "count_javascript_1_6_d_0_b9efa217af4a9619"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b9efa217af4a9619)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b9efa217af4a9619)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b9efa217af4a9619)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b9efa217af4a9619)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b9efa217af4a9619)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b9efa217af4a9619)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b9efa217af4a9619)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b9efa217af4a9619)]
    #[bench::space_run(args = (8usize), setup = setup_native_b9efa217af4a9619)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b9efa217af4a9619)]
    #[bench::alternating(args = (10usize), setup = setup_native_b9efa217af4a9619)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b9efa217af4a9619)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b9efa217af4a9619)]
    fn native_b9efa217af4a9619(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b9efa217af4a9619"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b9efa217af4a9619(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B9EFA217AF4A9619,
        GROUP_NAME,
        "count_rust_1_6_d_0_b9efa217af4a9619"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b9efa217af4a9619)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b9efa217af4a9619)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b9efa217af4a9619)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b9efa217af4a9619)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b9efa217af4a9619)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b9efa217af4a9619)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b9efa217af4a9619)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b9efa217af4a9619)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b9efa217af4a9619)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b9efa217af4a9619)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b9efa217af4a9619)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b9efa217af4a9619)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b9efa217af4a9619)]
    fn rust_b9efa217af4a9619(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b9efa217af4a9619"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b9efa217af4a9619(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B9EFA217AF4A9619,
        GROUP_NAME,
        "count_rust_1_6_d_0_b9efa217af4a9619"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b9efa217af4a9619)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b9efa217af4a9619)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b9efa217af4a9619)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b9efa217af4a9619)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b9efa217af4a9619)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b9efa217af4a9619)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b9efa217af4a9619)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b9efa217af4a9619)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b9efa217af4a9619)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b9efa217af4a9619)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b9efa217af4a9619)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b9efa217af4a9619)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b9efa217af4a9619)]
    fn reference_b9efa217af4a9619(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b9efa217af4a9619"
        );
        std::hint::black_box(result)
    }
    fn setup_native_482d92343f582a5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_482D92343F582A5F,
        GROUP_NAME,
        "count_javascript_4_at_s_s_482d92343f582a5f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_482d92343f582a5f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_482d92343f582a5f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_482d92343f582a5f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_482d92343f582a5f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_482d92343f582a5f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_482d92343f582a5f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_482d92343f582a5f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_482d92343f582a5f)]
    #[bench::space_run(args = (8usize), setup = setup_native_482d92343f582a5f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_482d92343f582a5f)]
    #[bench::alternating(args = (10usize), setup = setup_native_482d92343f582a5f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_482d92343f582a5f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_482d92343f582a5f)]
    fn native_482d92343f582a5f(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_482d92343f582a5f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_482d92343f582a5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_482D92343F582A5F,
        GROUP_NAME,
        "count_rust_4_at_s_s_482d92343f582a5f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_482d92343f582a5f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_482d92343f582a5f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_482d92343f582a5f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_482d92343f582a5f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_482d92343f582a5f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_482d92343f582a5f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_482d92343f582a5f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_482d92343f582a5f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_482d92343f582a5f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_482d92343f582a5f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_482d92343f582a5f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_482d92343f582a5f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_482d92343f582a5f)]
    fn rust_482d92343f582a5f(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_482d92343f582a5f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_482d92343f582a5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_482D92343F582A5F,
        GROUP_NAME,
        "count_rust_4_at_s_s_482d92343f582a5f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_482d92343f582a5f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_482d92343f582a5f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_482d92343f582a5f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_482d92343f582a5f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_482d92343f582a5f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_482d92343f582a5f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_482d92343f582a5f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_482d92343f582a5f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_482d92343f582a5f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_482d92343f582a5f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_482d92343f582a5f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_482d92343f582a5f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_482d92343f582a5f)]
    fn reference_482d92343f582a5f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_482d92343f582a5f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0ec690be19a5b14e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0EC690BE19A5B14E,
        GROUP_NAME,
        "count_javascript_r_n_s_yarn_0ec690be19a5b14e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0ec690be19a5b14e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0ec690be19a5b14e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0ec690be19a5b14e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0ec690be19a5b14e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0ec690be19a5b14e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0ec690be19a5b14e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0ec690be19a5b14e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0ec690be19a5b14e)]
    #[bench::space_run(args = (8usize), setup = setup_native_0ec690be19a5b14e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0ec690be19a5b14e)]
    #[bench::alternating(args = (10usize), setup = setup_native_0ec690be19a5b14e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0ec690be19a5b14e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0ec690be19a5b14e)]
    fn native_0ec690be19a5b14e(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0ec690be19a5b14e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0ec690be19a5b14e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0EC690BE19A5B14E,
        GROUP_NAME,
        "count_rust_r_n_s_yarn_0ec690be19a5b14e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0ec690be19a5b14e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0ec690be19a5b14e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0ec690be19a5b14e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0ec690be19a5b14e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0ec690be19a5b14e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0ec690be19a5b14e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0ec690be19a5b14e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0ec690be19a5b14e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0ec690be19a5b14e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0ec690be19a5b14e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0ec690be19a5b14e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0ec690be19a5b14e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0ec690be19a5b14e)]
    fn rust_0ec690be19a5b14e(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0ec690be19a5b14e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0ec690be19a5b14e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0EC690BE19A5B14E,
        GROUP_NAME,
        "count_rust_r_n_s_yarn_0ec690be19a5b14e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0ec690be19a5b14e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0ec690be19a5b14e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0ec690be19a5b14e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0ec690be19a5b14e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0ec690be19a5b14e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0ec690be19a5b14e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0ec690be19a5b14e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0ec690be19a5b14e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0ec690be19a5b14e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0ec690be19a5b14e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0ec690be19a5b14e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0ec690be19a5b14e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0ec690be19a5b14e)]
    fn reference_0ec690be19a5b14e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0ec690be19a5b14e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6c337db2dd1f1f3c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6C337DB2DD1F1F3C,
        GROUP_NAME,
        "count_javascript_sv_0_1_9_6c337db2dd1f1f3c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6c337db2dd1f1f3c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6c337db2dd1f1f3c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6c337db2dd1f1f3c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6c337db2dd1f1f3c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6c337db2dd1f1f3c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6c337db2dd1f1f3c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6c337db2dd1f1f3c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6c337db2dd1f1f3c)]
    #[bench::space_run(args = (8usize), setup = setup_native_6c337db2dd1f1f3c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6c337db2dd1f1f3c)]
    #[bench::alternating(args = (10usize), setup = setup_native_6c337db2dd1f1f3c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6c337db2dd1f1f3c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6c337db2dd1f1f3c)]
    fn native_6c337db2dd1f1f3c(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6c337db2dd1f1f3c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6c337db2dd1f1f3c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6C337DB2DD1F1F3C,
        GROUP_NAME,
        "count_rust_sv_0_1_9_6c337db2dd1f1f3c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6c337db2dd1f1f3c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6c337db2dd1f1f3c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6c337db2dd1f1f3c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6c337db2dd1f1f3c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6c337db2dd1f1f3c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6c337db2dd1f1f3c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6c337db2dd1f1f3c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6c337db2dd1f1f3c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6c337db2dd1f1f3c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6c337db2dd1f1f3c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6c337db2dd1f1f3c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6c337db2dd1f1f3c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6c337db2dd1f1f3c)]
    fn rust_6c337db2dd1f1f3c(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6c337db2dd1f1f3c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6c337db2dd1f1f3c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6C337DB2DD1F1F3C,
        GROUP_NAME,
        "count_rust_sv_0_1_9_6c337db2dd1f1f3c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6c337db2dd1f1f3c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6c337db2dd1f1f3c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6c337db2dd1f1f3c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6c337db2dd1f1f3c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6c337db2dd1f1f3c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6c337db2dd1f1f3c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6c337db2dd1f1f3c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6c337db2dd1f1f3c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6c337db2dd1f1f3c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6c337db2dd1f1f3c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6c337db2dd1f1f3c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6c337db2dd1f1f3c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6c337db2dd1f1f3c)]
    fn reference_6c337db2dd1f1f3c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6c337db2dd1f1f3c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e651e33371a38072(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E651E33371A38072,
        GROUP_NAME,
        "count_javascript_s_d_d_s_e651e33371a38072"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e651e33371a38072)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e651e33371a38072)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e651e33371a38072)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e651e33371a38072)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e651e33371a38072)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e651e33371a38072)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e651e33371a38072)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e651e33371a38072)]
    #[bench::space_run(args = (8usize), setup = setup_native_e651e33371a38072)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e651e33371a38072)]
    #[bench::alternating(args = (10usize), setup = setup_native_e651e33371a38072)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e651e33371a38072)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e651e33371a38072)]
    fn native_e651e33371a38072(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e651e33371a38072"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e651e33371a38072(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E651E33371A38072,
        GROUP_NAME,
        "count_rust_s_d_d_s_e651e33371a38072"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e651e33371a38072)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e651e33371a38072)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e651e33371a38072)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e651e33371a38072)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e651e33371a38072)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e651e33371a38072)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e651e33371a38072)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e651e33371a38072)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e651e33371a38072)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e651e33371a38072)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e651e33371a38072)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e651e33371a38072)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e651e33371a38072)]
    fn rust_e651e33371a38072(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e651e33371a38072"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e651e33371a38072(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E651E33371A38072,
        GROUP_NAME,
        "count_rust_s_d_d_s_e651e33371a38072"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e651e33371a38072)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e651e33371a38072)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e651e33371a38072)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e651e33371a38072)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e651e33371a38072)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e651e33371a38072)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e651e33371a38072)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e651e33371a38072)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e651e33371a38072)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e651e33371a38072)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e651e33371a38072)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e651e33371a38072)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e651e33371a38072)]
    fn reference_e651e33371a38072(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e651e33371a38072"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0178d08cb9194cc0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0178D08CB9194CC0,
        GROUP_NAME,
        "count_javascript_s_webpack_a_z_0178d08cb9194cc0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0178d08cb9194cc0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0178d08cb9194cc0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0178d08cb9194cc0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0178d08cb9194cc0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0178d08cb9194cc0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0178d08cb9194cc0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0178d08cb9194cc0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0178d08cb9194cc0)]
    #[bench::space_run(args = (8usize), setup = setup_native_0178d08cb9194cc0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0178d08cb9194cc0)]
    #[bench::alternating(args = (10usize), setup = setup_native_0178d08cb9194cc0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0178d08cb9194cc0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0178d08cb9194cc0)]
    fn native_0178d08cb9194cc0(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0178d08cb9194cc0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0178d08cb9194cc0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0178D08CB9194CC0,
        GROUP_NAME,
        "count_rust_s_webpack_a_z_0178d08cb9194cc0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0178d08cb9194cc0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0178d08cb9194cc0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0178d08cb9194cc0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0178d08cb9194cc0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0178d08cb9194cc0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0178d08cb9194cc0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0178d08cb9194cc0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0178d08cb9194cc0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0178d08cb9194cc0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0178d08cb9194cc0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0178d08cb9194cc0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0178d08cb9194cc0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0178d08cb9194cc0)]
    fn rust_0178d08cb9194cc0(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0178d08cb9194cc0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0178d08cb9194cc0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0178D08CB9194CC0,
        GROUP_NAME,
        "count_rust_s_webpack_a_z_0178d08cb9194cc0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0178d08cb9194cc0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0178d08cb9194cc0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0178d08cb9194cc0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0178d08cb9194cc0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0178d08cb9194cc0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0178d08cb9194cc0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0178d08cb9194cc0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0178d08cb9194cc0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0178d08cb9194cc0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0178d08cb9194cc0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0178d08cb9194cc0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0178d08cb9194cc0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0178d08cb9194cc0)]
    fn reference_0178d08cb9194cc0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0178d08cb9194cc0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0bb3a26a69283c41(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0BB3A26A69283C41,
        GROUP_NAME,
        "count_javascript_s_r_n_0bb3a26a69283c41"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0bb3a26a69283c41)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0bb3a26a69283c41)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0bb3a26a69283c41)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0bb3a26a69283c41)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0bb3a26a69283c41)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0bb3a26a69283c41)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0bb3a26a69283c41)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0bb3a26a69283c41)]
    #[bench::space_run(args = (8usize), setup = setup_native_0bb3a26a69283c41)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0bb3a26a69283c41)]
    #[bench::alternating(args = (10usize), setup = setup_native_0bb3a26a69283c41)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0bb3a26a69283c41)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0bb3a26a69283c41)]
    fn native_0bb3a26a69283c41(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0bb3a26a69283c41"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0bb3a26a69283c41(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0BB3A26A69283C41, GROUP_NAME, "count_rust_s_r_n_0bb3a26a69283c41")]
    #[bench::empty(args = (0usize), setup = setup_rust_0bb3a26a69283c41)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0bb3a26a69283c41)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0bb3a26a69283c41)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0bb3a26a69283c41)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0bb3a26a69283c41)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0bb3a26a69283c41)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0bb3a26a69283c41)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0bb3a26a69283c41)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0bb3a26a69283c41)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0bb3a26a69283c41)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0bb3a26a69283c41)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0bb3a26a69283c41)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0bb3a26a69283c41)]
    fn rust_0bb3a26a69283c41(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0bb3a26a69283c41"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0bb3a26a69283c41(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0BB3A26A69283C41,
        GROUP_NAME,
        "count_rust_s_r_n_0bb3a26a69283c41"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0bb3a26a69283c41)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0bb3a26a69283c41)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0bb3a26a69283c41)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0bb3a26a69283c41)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0bb3a26a69283c41)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0bb3a26a69283c41)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0bb3a26a69283c41)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0bb3a26a69283c41)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0bb3a26a69283c41)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0bb3a26a69283c41)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0bb3a26a69283c41)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0bb3a26a69283c41)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0bb3a26a69283c41)]
    fn reference_0bb3a26a69283c41(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0bb3a26a69283c41"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4e1d1f529f7ae139(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4E1D1F529F7AE139,
        GROUP_NAME,
        "count_javascript_s_d_s_s_4e1d1f529f7ae139"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4e1d1f529f7ae139)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4e1d1f529f7ae139)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4e1d1f529f7ae139)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4e1d1f529f7ae139)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4e1d1f529f7ae139)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4e1d1f529f7ae139)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4e1d1f529f7ae139)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4e1d1f529f7ae139)]
    #[bench::space_run(args = (8usize), setup = setup_native_4e1d1f529f7ae139)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4e1d1f529f7ae139)]
    #[bench::alternating(args = (10usize), setup = setup_native_4e1d1f529f7ae139)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4e1d1f529f7ae139)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4e1d1f529f7ae139)]
    fn native_4e1d1f529f7ae139(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4e1d1f529f7ae139"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4e1d1f529f7ae139(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4E1D1F529F7AE139,
        GROUP_NAME,
        "count_rust_s_d_s_s_4e1d1f529f7ae139"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4e1d1f529f7ae139)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4e1d1f529f7ae139)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4e1d1f529f7ae139)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4e1d1f529f7ae139)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4e1d1f529f7ae139)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4e1d1f529f7ae139)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4e1d1f529f7ae139)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4e1d1f529f7ae139)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4e1d1f529f7ae139)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4e1d1f529f7ae139)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4e1d1f529f7ae139)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4e1d1f529f7ae139)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4e1d1f529f7ae139)]
    fn rust_4e1d1f529f7ae139(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4e1d1f529f7ae139"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4e1d1f529f7ae139(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4E1D1F529F7AE139,
        GROUP_NAME,
        "count_rust_s_d_s_s_4e1d1f529f7ae139"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4e1d1f529f7ae139)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4e1d1f529f7ae139)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4e1d1f529f7ae139)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4e1d1f529f7ae139)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4e1d1f529f7ae139)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4e1d1f529f7ae139)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4e1d1f529f7ae139)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4e1d1f529f7ae139)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4e1d1f529f7ae139)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4e1d1f529f7ae139)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4e1d1f529f7ae139)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4e1d1f529f7ae139)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4e1d1f529f7ae139)]
    fn reference_4e1d1f529f7ae139(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4e1d1f529f7ae139"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a7cbc7c940654a14(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A7CBC7C940654A14,
        GROUP_NAME,
        "count_javascript_s_d_s_s_a7cbc7c940654a14"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a7cbc7c940654a14)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a7cbc7c940654a14)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a7cbc7c940654a14)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a7cbc7c940654a14)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a7cbc7c940654a14)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a7cbc7c940654a14)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a7cbc7c940654a14)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a7cbc7c940654a14)]
    #[bench::space_run(args = (8usize), setup = setup_native_a7cbc7c940654a14)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a7cbc7c940654a14)]
    #[bench::alternating(args = (10usize), setup = setup_native_a7cbc7c940654a14)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a7cbc7c940654a14)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a7cbc7c940654a14)]
    fn native_a7cbc7c940654a14(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a7cbc7c940654a14"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a7cbc7c940654a14(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A7CBC7C940654A14,
        GROUP_NAME,
        "count_rust_s_d_s_s_a7cbc7c940654a14"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a7cbc7c940654a14)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a7cbc7c940654a14)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a7cbc7c940654a14)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a7cbc7c940654a14)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a7cbc7c940654a14)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a7cbc7c940654a14)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a7cbc7c940654a14)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a7cbc7c940654a14)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a7cbc7c940654a14)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a7cbc7c940654a14)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a7cbc7c940654a14)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a7cbc7c940654a14)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a7cbc7c940654a14)]
    fn rust_a7cbc7c940654a14(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a7cbc7c940654a14"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a7cbc7c940654a14(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A7CBC7C940654A14,
        GROUP_NAME,
        "count_rust_s_d_s_s_a7cbc7c940654a14"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a7cbc7c940654a14)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a7cbc7c940654a14)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a7cbc7c940654a14)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a7cbc7c940654a14)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a7cbc7c940654a14)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a7cbc7c940654a14)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a7cbc7c940654a14)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a7cbc7c940654a14)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a7cbc7c940654a14)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a7cbc7c940654a14)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a7cbc7c940654a14)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a7cbc7c940654a14)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a7cbc7c940654a14)]
    fn reference_a7cbc7c940654a14(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a7cbc7c940654a14"
        );
        std::hint::black_box(result)
    }
    fn setup_native_47c5b56aa55e9c87(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_47C5B56AA55E9C87,
        GROUP_NAME,
        "count_javascript_s_function_create_d_47c5b56aa55e9c87"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_47c5b56aa55e9c87)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_47c5b56aa55e9c87)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_47c5b56aa55e9c87)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_47c5b56aa55e9c87)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_47c5b56aa55e9c87)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_47c5b56aa55e9c87)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_47c5b56aa55e9c87)]
    #[bench::zero_run(args = (7usize), setup = setup_native_47c5b56aa55e9c87)]
    #[bench::space_run(args = (8usize), setup = setup_native_47c5b56aa55e9c87)]
    #[bench::newline_run(args = (9usize), setup = setup_native_47c5b56aa55e9c87)]
    #[bench::alternating(args = (10usize), setup = setup_native_47c5b56aa55e9c87)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_47c5b56aa55e9c87)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_47c5b56aa55e9c87)]
    fn native_47c5b56aa55e9c87(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_47c5b56aa55e9c87"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_47c5b56aa55e9c87(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_47C5B56AA55E9C87,
        GROUP_NAME,
        "count_rust_s_function_create_d_47c5b56aa55e9c87"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_47c5b56aa55e9c87)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_47c5b56aa55e9c87)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_47c5b56aa55e9c87)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_47c5b56aa55e9c87)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_47c5b56aa55e9c87)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_47c5b56aa55e9c87)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_47c5b56aa55e9c87)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_47c5b56aa55e9c87)]
    #[bench::space_run(args = (8usize), setup = setup_rust_47c5b56aa55e9c87)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_47c5b56aa55e9c87)]
    #[bench::alternating(args = (10usize), setup = setup_rust_47c5b56aa55e9c87)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_47c5b56aa55e9c87)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_47c5b56aa55e9c87)]
    fn rust_47c5b56aa55e9c87(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_47c5b56aa55e9c87"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_47c5b56aa55e9c87(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_47C5B56AA55E9C87,
        GROUP_NAME,
        "count_rust_s_function_create_d_47c5b56aa55e9c87"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_47c5b56aa55e9c87)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_47c5b56aa55e9c87)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_47c5b56aa55e9c87)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_47c5b56aa55e9c87)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_47c5b56aa55e9c87)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_47c5b56aa55e9c87)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_47c5b56aa55e9c87)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_47c5b56aa55e9c87)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_47c5b56aa55e9c87)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_47c5b56aa55e9c87)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_47c5b56aa55e9c87)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_47c5b56aa55e9c87)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_47c5b56aa55e9c87)]
    fn reference_47c5b56aa55e9c87(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_47c5b56aa55e9c87"
        );
        std::hint::black_box(result)
    }
    fn setup_native_38a0ece5f6270d28(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_38A0ECE5F6270D28,
        GROUP_NAME,
        "count_javascript_s_highp_mediump_lowp_38a0ece5f6270d28"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_38a0ece5f6270d28)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_38a0ece5f6270d28)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_38a0ece5f6270d28)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_38a0ece5f6270d28)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_38a0ece5f6270d28)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_38a0ece5f6270d28)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_38a0ece5f6270d28)]
    #[bench::zero_run(args = (7usize), setup = setup_native_38a0ece5f6270d28)]
    #[bench::space_run(args = (8usize), setup = setup_native_38a0ece5f6270d28)]
    #[bench::newline_run(args = (9usize), setup = setup_native_38a0ece5f6270d28)]
    #[bench::alternating(args = (10usize), setup = setup_native_38a0ece5f6270d28)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_38a0ece5f6270d28)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_38a0ece5f6270d28)]
    fn native_38a0ece5f6270d28(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_38a0ece5f6270d28"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_38a0ece5f6270d28(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_38A0ECE5F6270D28,
        GROUP_NAME,
        "count_rust_s_highp_mediump_lowp_38a0ece5f6270d28"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_38a0ece5f6270d28)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_38a0ece5f6270d28)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_38a0ece5f6270d28)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_38a0ece5f6270d28)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_38a0ece5f6270d28)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_38a0ece5f6270d28)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_38a0ece5f6270d28)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_38a0ece5f6270d28)]
    #[bench::space_run(args = (8usize), setup = setup_rust_38a0ece5f6270d28)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_38a0ece5f6270d28)]
    #[bench::alternating(args = (10usize), setup = setup_rust_38a0ece5f6270d28)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_38a0ece5f6270d28)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_38a0ece5f6270d28)]
    fn rust_38a0ece5f6270d28(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_38a0ece5f6270d28"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_38a0ece5f6270d28(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_38A0ECE5F6270D28,
        GROUP_NAME,
        "count_rust_s_highp_mediump_lowp_38a0ece5f6270d28"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_38a0ece5f6270d28)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_38a0ece5f6270d28)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_38a0ece5f6270d28)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_38a0ece5f6270d28)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_38a0ece5f6270d28)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_38a0ece5f6270d28)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_38a0ece5f6270d28)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_38a0ece5f6270d28)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_38a0ece5f6270d28)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_38a0ece5f6270d28)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_38a0ece5f6270d28)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_38a0ece5f6270d28)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_38a0ece5f6270d28)]
    fn reference_38a0ece5f6270d28(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_38a0ece5f6270d28"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5ae261ad030d1e18(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5AE261AD030D1E18,
        GROUP_NAME,
        "count_javascript_s_export_s_w_5ae261ad030d1e18"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5ae261ad030d1e18)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5ae261ad030d1e18)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5ae261ad030d1e18)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5ae261ad030d1e18)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5ae261ad030d1e18)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5ae261ad030d1e18)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5ae261ad030d1e18)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5ae261ad030d1e18)]
    #[bench::space_run(args = (8usize), setup = setup_native_5ae261ad030d1e18)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5ae261ad030d1e18)]
    #[bench::alternating(args = (10usize), setup = setup_native_5ae261ad030d1e18)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5ae261ad030d1e18)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5ae261ad030d1e18)]
    fn native_5ae261ad030d1e18(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5ae261ad030d1e18"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5ae261ad030d1e18(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5AE261AD030D1E18,
        GROUP_NAME,
        "count_rust_s_export_s_w_5ae261ad030d1e18"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5ae261ad030d1e18)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5ae261ad030d1e18)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5ae261ad030d1e18)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5ae261ad030d1e18)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5ae261ad030d1e18)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5ae261ad030d1e18)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5ae261ad030d1e18)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5ae261ad030d1e18)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5ae261ad030d1e18)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5ae261ad030d1e18)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5ae261ad030d1e18)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5ae261ad030d1e18)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5ae261ad030d1e18)]
    fn rust_5ae261ad030d1e18(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5ae261ad030d1e18"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5ae261ad030d1e18(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5AE261AD030D1E18,
        GROUP_NAME,
        "count_rust_s_export_s_w_5ae261ad030d1e18"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5ae261ad030d1e18)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5ae261ad030d1e18)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5ae261ad030d1e18)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5ae261ad030d1e18)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5ae261ad030d1e18)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5ae261ad030d1e18)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5ae261ad030d1e18)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5ae261ad030d1e18)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5ae261ad030d1e18)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5ae261ad030d1e18)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5ae261ad030d1e18)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5ae261ad030d1e18)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5ae261ad030d1e18)]
    fn reference_5ae261ad030d1e18(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5ae261ad030d1e18"
        );
        std::hint::black_box(result)
    }
    fn setup_native_585c57501d4b2a72(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_585C57501D4B2A72,
        GROUP_NAME,
        "count_javascript_s_n_r_585c57501d4b2a72"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_585c57501d4b2a72)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_585c57501d4b2a72)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_585c57501d4b2a72)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_585c57501d4b2a72)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_585c57501d4b2a72)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_585c57501d4b2a72)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_585c57501d4b2a72)]
    #[bench::zero_run(args = (7usize), setup = setup_native_585c57501d4b2a72)]
    #[bench::space_run(args = (8usize), setup = setup_native_585c57501d4b2a72)]
    #[bench::newline_run(args = (9usize), setup = setup_native_585c57501d4b2a72)]
    #[bench::alternating(args = (10usize), setup = setup_native_585c57501d4b2a72)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_585c57501d4b2a72)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_585c57501d4b2a72)]
    fn native_585c57501d4b2a72(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_585c57501d4b2a72"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_585c57501d4b2a72(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_585C57501D4B2A72, GROUP_NAME, "count_rust_s_n_r_585c57501d4b2a72")]
    #[bench::empty(args = (0usize), setup = setup_rust_585c57501d4b2a72)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_585c57501d4b2a72)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_585c57501d4b2a72)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_585c57501d4b2a72)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_585c57501d4b2a72)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_585c57501d4b2a72)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_585c57501d4b2a72)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_585c57501d4b2a72)]
    #[bench::space_run(args = (8usize), setup = setup_rust_585c57501d4b2a72)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_585c57501d4b2a72)]
    #[bench::alternating(args = (10usize), setup = setup_rust_585c57501d4b2a72)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_585c57501d4b2a72)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_585c57501d4b2a72)]
    fn rust_585c57501d4b2a72(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_585c57501d4b2a72"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_585c57501d4b2a72(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_585C57501D4B2A72,
        GROUP_NAME,
        "count_rust_s_n_r_585c57501d4b2a72"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_585c57501d4b2a72)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_585c57501d4b2a72)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_585c57501d4b2a72)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_585c57501d4b2a72)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_585c57501d4b2a72)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_585c57501d4b2a72)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_585c57501d4b2a72)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_585c57501d4b2a72)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_585c57501d4b2a72)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_585c57501d4b2a72)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_585c57501d4b2a72)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_585c57501d4b2a72)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_585c57501d4b2a72)]
    fn reference_585c57501d4b2a72(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_585c57501d4b2a72"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b7b56da4001f6908(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B7B56DA4001F6908,
        GROUP_NAME,
        "count_javascript_s_at_file_https_b7b56da4001f6908"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b7b56da4001f6908)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b7b56da4001f6908)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b7b56da4001f6908)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b7b56da4001f6908)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b7b56da4001f6908)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b7b56da4001f6908)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b7b56da4001f6908)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b7b56da4001f6908)]
    #[bench::space_run(args = (8usize), setup = setup_native_b7b56da4001f6908)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b7b56da4001f6908)]
    #[bench::alternating(args = (10usize), setup = setup_native_b7b56da4001f6908)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b7b56da4001f6908)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b7b56da4001f6908)]
    fn native_b7b56da4001f6908(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b7b56da4001f6908"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b7b56da4001f6908(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B7B56DA4001F6908,
        GROUP_NAME,
        "count_rust_s_at_file_https_b7b56da4001f6908"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b7b56da4001f6908)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b7b56da4001f6908)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b7b56da4001f6908)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b7b56da4001f6908)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b7b56da4001f6908)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b7b56da4001f6908)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b7b56da4001f6908)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b7b56da4001f6908)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b7b56da4001f6908)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b7b56da4001f6908)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b7b56da4001f6908)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b7b56da4001f6908)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b7b56da4001f6908)]
    fn rust_b7b56da4001f6908(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b7b56da4001f6908"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b7b56da4001f6908(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B7B56DA4001F6908,
        GROUP_NAME,
        "count_rust_s_at_file_https_b7b56da4001f6908"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b7b56da4001f6908)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b7b56da4001f6908)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b7b56da4001f6908)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b7b56da4001f6908)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b7b56da4001f6908)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b7b56da4001f6908)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b7b56da4001f6908)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b7b56da4001f6908)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b7b56da4001f6908)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b7b56da4001f6908)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b7b56da4001f6908)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b7b56da4001f6908)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b7b56da4001f6908)]
    fn reference_b7b56da4001f6908(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b7b56da4001f6908"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5f8e34d298c58412(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5F8E34D298C58412,
        GROUP_NAME,
        "count_javascript_tar_gz_tgz_5f8e34d298c58412"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5f8e34d298c58412)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5f8e34d298c58412)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5f8e34d298c58412)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5f8e34d298c58412)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5f8e34d298c58412)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5f8e34d298c58412)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5f8e34d298c58412)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5f8e34d298c58412)]
    #[bench::space_run(args = (8usize), setup = setup_native_5f8e34d298c58412)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5f8e34d298c58412)]
    #[bench::alternating(args = (10usize), setup = setup_native_5f8e34d298c58412)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5f8e34d298c58412)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5f8e34d298c58412)]
    fn native_5f8e34d298c58412(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5f8e34d298c58412"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5f8e34d298c58412(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5F8E34D298C58412,
        GROUP_NAME,
        "count_rust_tar_gz_tgz_5f8e34d298c58412"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5f8e34d298c58412)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5f8e34d298c58412)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5f8e34d298c58412)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5f8e34d298c58412)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5f8e34d298c58412)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5f8e34d298c58412)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5f8e34d298c58412)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5f8e34d298c58412)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5f8e34d298c58412)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5f8e34d298c58412)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5f8e34d298c58412)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5f8e34d298c58412)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5f8e34d298c58412)]
    fn rust_5f8e34d298c58412(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5f8e34d298c58412"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5f8e34d298c58412(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5F8E34D298C58412,
        GROUP_NAME,
        "count_rust_tar_gz_tgz_5f8e34d298c58412"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5f8e34d298c58412)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5f8e34d298c58412)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5f8e34d298c58412)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5f8e34d298c58412)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5f8e34d298c58412)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5f8e34d298c58412)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5f8e34d298c58412)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5f8e34d298c58412)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5f8e34d298c58412)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5f8e34d298c58412)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5f8e34d298c58412)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5f8e34d298c58412)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5f8e34d298c58412)]
    fn reference_5f8e34d298c58412(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5f8e34d298c58412"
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
                criterion::BenchmarkId::new(NATIVE_670FD0AF45DDC730.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_670fd0af45ddc730(regime);
                    bencher.iter(|| native_670fd0af45ddc730(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_670FD0AF45DDC730.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_670fd0af45ddc730(regime);
                    bencher.iter(|| rust_670fd0af45ddc730(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_670FD0AF45DDC730.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_670fd0af45ddc730(regime);
                    bencher.iter(|| reference_670fd0af45ddc730(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D47B8338339FB8FE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d47b8338339fb8fe(regime);
                    bencher.iter(|| native_d47b8338339fb8fe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D47B8338339FB8FE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d47b8338339fb8fe(regime);
                    bencher.iter(|| rust_d47b8338339fb8fe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D47B8338339FB8FE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d47b8338339fb8fe(regime);
                    bencher.iter(|| reference_d47b8338339fb8fe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_952927C49514BA27.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_952927c49514ba27(regime);
                    bencher.iter(|| native_952927c49514ba27(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_952927C49514BA27.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_952927c49514ba27(regime);
                    bencher.iter(|| rust_952927c49514ba27(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_952927C49514BA27.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_952927c49514ba27(regime);
                    bencher.iter(|| reference_952927c49514ba27(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BA2C34480623F4BD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ba2c34480623f4bd(regime);
                    bencher.iter(|| rust_ba2c34480623f4bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BA2C34480623F4BD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ba2c34480623f4bd(regime);
                    bencher.iter(|| reference_ba2c34480623f4bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_270A2FAD9B29D467.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_270a2fad9b29d467(regime);
                    bencher.iter(|| native_270a2fad9b29d467(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_270A2FAD9B29D467.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_270a2fad9b29d467(regime);
                    bencher.iter(|| rust_270a2fad9b29d467(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_270A2FAD9B29D467.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_270a2fad9b29d467(regime);
                    bencher.iter(|| reference_270a2fad9b29d467(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F4A192362BB3A689.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f4a192362bb3a689(regime);
                    bencher.iter(|| native_f4a192362bb3a689(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F4A192362BB3A689.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f4a192362bb3a689(regime);
                    bencher.iter(|| rust_f4a192362bb3a689(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F4A192362BB3A689.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f4a192362bb3a689(regime);
                    bencher.iter(|| reference_f4a192362bb3a689(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_09EA2B5276D34244.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_09ea2b5276d34244(regime);
                    bencher.iter(|| native_09ea2b5276d34244(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_09EA2B5276D34244.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_09ea2b5276d34244(regime);
                    bencher.iter(|| rust_09ea2b5276d34244(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_09EA2B5276D34244.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_09ea2b5276d34244(regime);
                    bencher.iter(|| reference_09ea2b5276d34244(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D35E7B08F7CF3B9A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d35e7b08f7cf3b9a(regime);
                    bencher.iter(|| rust_d35e7b08f7cf3b9a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D35E7B08F7CF3B9A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d35e7b08f7cf3b9a(regime);
                    bencher.iter(|| reference_d35e7b08f7cf3b9a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_581B1E7881016BEC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_581b1e7881016bec(regime);
                    bencher.iter(|| rust_581b1e7881016bec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_581B1E7881016BEC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_581b1e7881016bec(regime);
                    bencher.iter(|| reference_581b1e7881016bec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_80D977B4C34F2915.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_80d977b4c34f2915(regime);
                    bencher.iter(|| native_80d977b4c34f2915(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_80D977B4C34F2915.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_80d977b4c34f2915(regime);
                    bencher.iter(|| rust_80d977b4c34f2915(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_80D977B4C34F2915.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_80d977b4c34f2915(regime);
                    bencher.iter(|| reference_80d977b4c34f2915(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_730F7AFCE28F5D8A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_730f7afce28f5d8a(regime);
                    bencher.iter(|| native_730f7afce28f5d8a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_730F7AFCE28F5D8A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_730f7afce28f5d8a(regime);
                    bencher.iter(|| rust_730f7afce28f5d8a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_730F7AFCE28F5D8A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_730f7afce28f5d8a(regime);
                    bencher.iter(|| reference_730f7afce28f5d8a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7738F180C5CD572C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7738f180c5cd572c(regime);
                    bencher.iter(|| native_7738f180c5cd572c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7738F180C5CD572C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7738f180c5cd572c(regime);
                    bencher.iter(|| rust_7738f180c5cd572c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7738F180C5CD572C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7738f180c5cd572c(regime);
                    bencher.iter(|| reference_7738f180c5cd572c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_198691EAA5C59988.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_198691eaa5c59988(regime);
                    bencher.iter(|| native_198691eaa5c59988(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_198691EAA5C59988.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_198691eaa5c59988(regime);
                    bencher.iter(|| rust_198691eaa5c59988(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_198691EAA5C59988.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_198691eaa5c59988(regime);
                    bencher.iter(|| reference_198691eaa5c59988(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1DC23E8DCE5D6975.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1dc23e8dce5d6975(regime);
                    bencher.iter(|| native_1dc23e8dce5d6975(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1DC23E8DCE5D6975.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1dc23e8dce5d6975(regime);
                    bencher.iter(|| rust_1dc23e8dce5d6975(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1DC23E8DCE5D6975.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1dc23e8dce5d6975(regime);
                    bencher.iter(|| reference_1dc23e8dce5d6975(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_405504FCF725F3AD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_405504fcf725f3ad(regime);
                    bencher.iter(|| native_405504fcf725f3ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_405504FCF725F3AD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_405504fcf725f3ad(regime);
                    bencher.iter(|| rust_405504fcf725f3ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_405504FCF725F3AD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_405504fcf725f3ad(regime);
                    bencher.iter(|| reference_405504fcf725f3ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AFDE747846C77466.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_afde747846c77466(regime);
                    bencher.iter(|| native_afde747846c77466(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AFDE747846C77466.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_afde747846c77466(regime);
                    bencher.iter(|| rust_afde747846c77466(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AFDE747846C77466.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_afde747846c77466(regime);
                    bencher.iter(|| reference_afde747846c77466(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_971F6E75BEF1C878.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_971f6e75bef1c878(regime);
                    bencher.iter(|| native_971f6e75bef1c878(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_971F6E75BEF1C878.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_971f6e75bef1c878(regime);
                    bencher.iter(|| rust_971f6e75bef1c878(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_971F6E75BEF1C878.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_971f6e75bef1c878(regime);
                    bencher.iter(|| reference_971f6e75bef1c878(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B9EFA217AF4A9619.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b9efa217af4a9619(regime);
                    bencher.iter(|| native_b9efa217af4a9619(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B9EFA217AF4A9619.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b9efa217af4a9619(regime);
                    bencher.iter(|| rust_b9efa217af4a9619(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B9EFA217AF4A9619.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b9efa217af4a9619(regime);
                    bencher.iter(|| reference_b9efa217af4a9619(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_482D92343F582A5F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_482d92343f582a5f(regime);
                    bencher.iter(|| native_482d92343f582a5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_482D92343F582A5F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_482d92343f582a5f(regime);
                    bencher.iter(|| rust_482d92343f582a5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_482D92343F582A5F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_482d92343f582a5f(regime);
                    bencher.iter(|| reference_482d92343f582a5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0EC690BE19A5B14E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0ec690be19a5b14e(regime);
                    bencher.iter(|| native_0ec690be19a5b14e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0EC690BE19A5B14E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0ec690be19a5b14e(regime);
                    bencher.iter(|| rust_0ec690be19a5b14e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0EC690BE19A5B14E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0ec690be19a5b14e(regime);
                    bencher.iter(|| reference_0ec690be19a5b14e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6C337DB2DD1F1F3C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6c337db2dd1f1f3c(regime);
                    bencher.iter(|| native_6c337db2dd1f1f3c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6C337DB2DD1F1F3C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6c337db2dd1f1f3c(regime);
                    bencher.iter(|| rust_6c337db2dd1f1f3c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6C337DB2DD1F1F3C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6c337db2dd1f1f3c(regime);
                    bencher.iter(|| reference_6c337db2dd1f1f3c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E651E33371A38072.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e651e33371a38072(regime);
                    bencher.iter(|| native_e651e33371a38072(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E651E33371A38072.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e651e33371a38072(regime);
                    bencher.iter(|| rust_e651e33371a38072(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E651E33371A38072.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e651e33371a38072(regime);
                    bencher.iter(|| reference_e651e33371a38072(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0178D08CB9194CC0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0178d08cb9194cc0(regime);
                    bencher.iter(|| native_0178d08cb9194cc0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0178D08CB9194CC0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0178d08cb9194cc0(regime);
                    bencher.iter(|| rust_0178d08cb9194cc0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0178D08CB9194CC0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0178d08cb9194cc0(regime);
                    bencher.iter(|| reference_0178d08cb9194cc0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0BB3A26A69283C41.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0bb3a26a69283c41(regime);
                    bencher.iter(|| native_0bb3a26a69283c41(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0BB3A26A69283C41.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0bb3a26a69283c41(regime);
                    bencher.iter(|| rust_0bb3a26a69283c41(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0BB3A26A69283C41.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0bb3a26a69283c41(regime);
                    bencher.iter(|| reference_0bb3a26a69283c41(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4E1D1F529F7AE139.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4e1d1f529f7ae139(regime);
                    bencher.iter(|| native_4e1d1f529f7ae139(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4E1D1F529F7AE139.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4e1d1f529f7ae139(regime);
                    bencher.iter(|| rust_4e1d1f529f7ae139(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4E1D1F529F7AE139.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4e1d1f529f7ae139(regime);
                    bencher.iter(|| reference_4e1d1f529f7ae139(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A7CBC7C940654A14.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a7cbc7c940654a14(regime);
                    bencher.iter(|| native_a7cbc7c940654a14(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A7CBC7C940654A14.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a7cbc7c940654a14(regime);
                    bencher.iter(|| rust_a7cbc7c940654a14(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A7CBC7C940654A14.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a7cbc7c940654a14(regime);
                    bencher.iter(|| reference_a7cbc7c940654a14(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_47C5B56AA55E9C87.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_47c5b56aa55e9c87(regime);
                    bencher.iter(|| native_47c5b56aa55e9c87(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_47C5B56AA55E9C87.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_47c5b56aa55e9c87(regime);
                    bencher.iter(|| rust_47c5b56aa55e9c87(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_47C5B56AA55E9C87.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_47c5b56aa55e9c87(regime);
                    bencher.iter(|| reference_47c5b56aa55e9c87(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_38A0ECE5F6270D28.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_38a0ece5f6270d28(regime);
                    bencher.iter(|| native_38a0ece5f6270d28(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_38A0ECE5F6270D28.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_38a0ece5f6270d28(regime);
                    bencher.iter(|| rust_38a0ece5f6270d28(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_38A0ECE5F6270D28.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_38a0ece5f6270d28(regime);
                    bencher.iter(|| reference_38a0ece5f6270d28(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5AE261AD030D1E18.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5ae261ad030d1e18(regime);
                    bencher.iter(|| native_5ae261ad030d1e18(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5AE261AD030D1E18.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5ae261ad030d1e18(regime);
                    bencher.iter(|| rust_5ae261ad030d1e18(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5AE261AD030D1E18.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5ae261ad030d1e18(regime);
                    bencher.iter(|| reference_5ae261ad030d1e18(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_585C57501D4B2A72.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_585c57501d4b2a72(regime);
                    bencher.iter(|| native_585c57501d4b2a72(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_585C57501D4B2A72.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_585c57501d4b2a72(regime);
                    bencher.iter(|| rust_585c57501d4b2a72(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_585C57501D4B2A72.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_585c57501d4b2a72(regime);
                    bencher.iter(|| reference_585c57501d4b2a72(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B7B56DA4001F6908.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b7b56da4001f6908(regime);
                    bencher.iter(|| native_b7b56da4001f6908(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B7B56DA4001F6908.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b7b56da4001f6908(regime);
                    bencher.iter(|| rust_b7b56da4001f6908(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B7B56DA4001F6908.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b7b56da4001f6908(regime);
                    bencher.iter(|| reference_b7b56da4001f6908(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5F8E34D298C58412.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5f8e34d298c58412(regime);
                    bencher.iter(|| native_5f8e34d298c58412(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5F8E34D298C58412.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5f8e34d298c58412(regime);
                    bencher.iter(|| rust_5f8e34d298c58412(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5F8E34D298C58412.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5f8e34d298c58412(regime);
                    bencher.iter(|| reference_5f8e34d298c58412(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_670FD0AF45DDC730 , RUST_670FD0AF45DDC730 , REFERENCE_670FD0AF45DDC730 , NATIVE_D47B8338339FB8FE , RUST_D47B8338339FB8FE , REFERENCE_D47B8338339FB8FE , NATIVE_952927C49514BA27 , RUST_952927C49514BA27 , REFERENCE_952927C49514BA27 , RUST_BA2C34480623F4BD , REFERENCE_BA2C34480623F4BD , NATIVE_270A2FAD9B29D467 , RUST_270A2FAD9B29D467 , REFERENCE_270A2FAD9B29D467 , NATIVE_F4A192362BB3A689 , RUST_F4A192362BB3A689 , REFERENCE_F4A192362BB3A689 , NATIVE_09EA2B5276D34244 , RUST_09EA2B5276D34244 , REFERENCE_09EA2B5276D34244 , RUST_D35E7B08F7CF3B9A , REFERENCE_D35E7B08F7CF3B9A , RUST_581B1E7881016BEC , REFERENCE_581B1E7881016BEC , NATIVE_80D977B4C34F2915 , RUST_80D977B4C34F2915 , REFERENCE_80D977B4C34F2915 , NATIVE_730F7AFCE28F5D8A , RUST_730F7AFCE28F5D8A , REFERENCE_730F7AFCE28F5D8A , NATIVE_7738F180C5CD572C , RUST_7738F180C5CD572C , REFERENCE_7738F180C5CD572C , NATIVE_198691EAA5C59988 , RUST_198691EAA5C59988 , REFERENCE_198691EAA5C59988 , NATIVE_1DC23E8DCE5D6975 , RUST_1DC23E8DCE5D6975 , REFERENCE_1DC23E8DCE5D6975 , NATIVE_405504FCF725F3AD , RUST_405504FCF725F3AD , REFERENCE_405504FCF725F3AD , NATIVE_AFDE747846C77466 , RUST_AFDE747846C77466 , REFERENCE_AFDE747846C77466 , NATIVE_971F6E75BEF1C878 , RUST_971F6E75BEF1C878 , REFERENCE_971F6E75BEF1C878 , NATIVE_B9EFA217AF4A9619 , RUST_B9EFA217AF4A9619 , REFERENCE_B9EFA217AF4A9619 , NATIVE_482D92343F582A5F , RUST_482D92343F582A5F , REFERENCE_482D92343F582A5F , NATIVE_0EC690BE19A5B14E , RUST_0EC690BE19A5B14E , REFERENCE_0EC690BE19A5B14E , NATIVE_6C337DB2DD1F1F3C , RUST_6C337DB2DD1F1F3C , REFERENCE_6C337DB2DD1F1F3C , NATIVE_E651E33371A38072 , RUST_E651E33371A38072 , REFERENCE_E651E33371A38072 , NATIVE_0178D08CB9194CC0 , RUST_0178D08CB9194CC0 , REFERENCE_0178D08CB9194CC0 , NATIVE_0BB3A26A69283C41 , RUST_0BB3A26A69283C41 , REFERENCE_0BB3A26A69283C41 , NATIVE_4E1D1F529F7AE139 , RUST_4E1D1F529F7AE139 , REFERENCE_4E1D1F529F7AE139 , NATIVE_A7CBC7C940654A14 , RUST_A7CBC7C940654A14 , REFERENCE_A7CBC7C940654A14 , NATIVE_47C5B56AA55E9C87 , RUST_47C5B56AA55E9C87 , REFERENCE_47C5B56AA55E9C87 , NATIVE_38A0ECE5F6270D28 , RUST_38A0ECE5F6270D28 , REFERENCE_38A0ECE5F6270D28 , NATIVE_5AE261AD030D1E18 , RUST_5AE261AD030D1E18 , REFERENCE_5AE261AD030D1E18 , NATIVE_585C57501D4B2A72 , RUST_585C57501D4B2A72 , REFERENCE_585C57501D4B2A72 , NATIVE_B7B56DA4001F6908 , RUST_B7B56DA4001F6908 , REFERENCE_B7B56DA4001F6908 , NATIVE_5F8E34D298C58412 , RUST_5F8E34D298C58412 , REFERENCE_5F8E34D298C58412] , } , } ,);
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
