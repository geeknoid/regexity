//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_alternation_unicode_anchored_002";
regexity::regex!(
    Native0,
    "^__WEBPACK_MODULE_REFERENCE__(\\d+)_([\\da-f]+|ns)(_call)?(_directImport)?(_deferredImport)?(_mangleableNs)?(_moduleExportsAccess)?(?:_asiSafe(\\d))?__$",
    dialect = JavaScript
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "^__WEBPACK_MODULE_REFERENCE__(\\d+)_([\\da-f]+|ns)(_call)?(_directImport)?(_deferredImport)?(_mangleableNs)?(_moduleExportsAccess)?(?:_asiSafe(\\d))?__$",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "^\\/((?:\\\\\\/|[^/])+)\\/([dgimuvys]*)$",
    dialect = JavaScript
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "^\\/((?:\\\\\\/|[^/])+)\\/([dgimuvys]*)$",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "^\"((?:[^\"\\\\]|\\\\.)*)\"$",
    dialect = JavaScript
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^\"((?:[^\"\\\\]|\\\\.)*)\"$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "^@(since|proposed|deprecated)(.*)",
    dialect = JavaScript
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^@(since|proposed|deprecated)(.*)", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "^https:\\/\\/npm\\.pkg\\.github\\.com\\/download\\/(?:@[^/]+)\\/(?:[^/]+)\\/(?:[^/]+)\\/(?:[0-9a-f]+)(?:#|$)",
    dialect = JavaScript
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "^https:\\/\\/npm\\.pkg\\.github\\.com\\/download\\/(?:@[^/]+)\\/(?:[^/]+)\\/(?:[^/]+)\\/(?:[0-9a-f]+)(?:#|$)",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "^\\/\\*[\\s\\S]*?(?:\\*\\/|$)",
    dialect = JavaScript
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^\\/\\*[\\s\\S]*?(?:\\*\\/|$)", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "^<\\!--[\\s\\S]*?(?:-\\->|$)",
    dialect = JavaScript
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^<\\!--[\\s\\S]*?(?:-\\->|$)", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "^#![^\\r\\n\\u2028\\u2029]*(?:\\r\\n|[\\r\\n\\u2028\\u2029])?",
    dialect = JavaScript
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "^#![^\\r\\n\\u2028\\u2029]*(?:\\r\\n|[\\r\\n\\u2028\\u2029])?",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "^<!--\\s*prettier-ignore(?:-(start|end))?\\s*-->$",
    dialect = JavaScript
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "^<!--\\s*prettier-ignore(?:-(start|end))?\\s*-->$",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "^\\*\\s*@(?:format|prettier)\\s*$",
    dialect = JavaScript
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^\\*\\s*@(?:format|prettier)\\s*$", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "^\\(\\s*(?:without|with)\\s*:.+\\)$",
    dialect = JavaScript
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "^\\(\\s*(?:without|with)\\s*:.+\\)$",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "^@\\\"(?:[^\\\"]|\\\"\\\")*(?:\\\"|$)",
    dialect = JavaScript
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "^@\\\"(?:[^\\\"]|\\\"\\\")*(?:\\\"|$)",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "^\\/\\/\\/?\\s*@(ts-expect-error|ts-ignore)",
    dialect = JavaScript
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "^\\/\\/\\/?\\s*@(ts-expect-error|ts-ignore)",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "^---\\r?\\n([\\s\\S]*?)\\r?\\n---(?:\\r?\\n|$)([\\s\\S]*)$",
    dialect = JavaScript
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "^---\\r?\\n([\\s\\S]*?)\\r?\\n---(?:\\r?\\n|$)([\\s\\S]*)$",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "^---\\r?\\n([\\s\\S]*?)\\r?\\n---(?:\\r?\\n|$)",
    dialect = JavaScript
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "^---\\r?\\n([\\s\\S]*?)\\r?\\n---(?:\\r?\\n|$)",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^<!\\w[^>]*(?:>|$)", dialect = JavaScript);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^<!\\w[^>]*(?:>|$)", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "^\"(?:\\.{0,2}\\/|[a-zA-Z][\\w+.-]*:)",
    dialect = JavaScript
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "^\"(?:\\.{0,2}\\/|[a-zA-Z][\\w+.-]*:)",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "^#(?:(?:define|e(?:l|nd)if|else|error|ifn?def|include|line|pragma|undef|warning)\\b|[^\\r\\n]*)",
    dialect = JavaScript
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "^#(?:(?:define|e(?:l|nd)if|else|error|ifn?def|include|line|pragma|undef|warning)\\b|[^\\r\\n]*)",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "^#(?:[\\da-f]{3,4}|[\\da-f]{6}|[\\da-f]{8})$",
    dialect = JavaScript
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "^#(?:[\\da-f]{3,4}|[\\da-f]{6}|[\\da-f]{8})$",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "^([^@][^/]*)\\/|^(@[^/]+\\/[^/]+)\\/",
    dialect = JavaScript
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "^([^@][^/]*)\\/|^(@[^/]+\\/[^/]+)\\/",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "^(?:[a-z]:[\\\\/]|[/\\\\]{2}[^/\\\\])",
    dialect = JavaScript
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "^(?:[a-z]:[\\\\/]|[/\\\\]{2}[^/\\\\])",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "^(?:.+?Pattern|RestElement|SpreadProperty|ExperimentalRestProperty|Property)$",
    dialect = JavaScript
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "^(?:.+?Pattern|RestElement|SpreadProperty|ExperimentalRestProperty|Property)$",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "^[\\d ]+$|^[A-Fa-f0-9]{64,64}$",
    dialect = JavaScript
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^[\\d ]+$|^[A-Fa-f0-9]{64,64}$", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "^(?:\\s*(<[\\w\\W]+>)[^>]*|#([\\w-]+))$",
    dialect = JavaScript
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "^(?:\\s*(<[\\w\\W]+>)[^>]*|#([\\w-]+))$",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "^(?:[@_]?[A-Z]+[a-z][A-Za-z_$@0-9]*|\\w+_t\\b)",
    dialect = JavaScript
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "^(?:[@_]?[A-Z]+[a-z][A-Za-z_$@0-9]*|\\w+_t\\b)",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "^(?:>?\\s*\\d+\\s+\\|.*|\\s+\\|\\s*\\^.*)\\r?\\n",
    dialect = JavaScript
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "^(?:>?\\s*\\d+\\s+\\|.*|\\s+\\|\\s*\\^.*)\\r?\\n",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "^(?:\\.{0,2}\\/|[a-zA-Z][\\w+.-]*:)",
    dialect = JavaScript
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "^(?:\\.{0,2}\\/|[a-zA-Z][\\w+.-]*:)",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "^(?:#([\\w-]+)|(\\.?[a-z][\\w-]*))$",
    dialect = JavaScript
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "^(?:#([\\w-]+)|(\\.?[a-z][\\w-]*))$",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "^(?:\\\"[^\\\"]*\\\"?|\\'[^\\']*\\'?)",
    dialect = JavaScript
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "^(?:\\\"[^\\\"]*\\\"?|\\'[^\\']*\\'?)",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "^(?:\\{[\\w\\W]*\\}|\\[[\\w\\W]*\\])$",
    dialect = JavaScript
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "^(?:\\{[\\w\\W]*\\}|\\[[\\w\\W]*\\])$",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^(?:'.*'|\".*\"|`.*`)$", dialect = JavaScript);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^(?:'.*'|\".*\"|`.*`)$", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "^(?:\\'(?:[^\\\\\\'\\r\\n]|\\\\.)*(?:\\'|$)|\\\"(?:[^\\\\\\\"\\r\\n]|\\\\.)*(?:\\\"|$))",
    dialect = JavaScript
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "^(?:\\'(?:[^\\\\\\'\\r\\n]|\\\\.)*(?:\\'|$)|\\\"(?:[^\\\\\\\"\\r\\n]|\\\\.)*(?:\\\"|$))",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 12351usize,
        id: "fd5d68bc0928c9e5",
        pattern: "^__WEBPACK_MODULE_REFERENCE__(\\d+)_([\\da-f]+|ns)(_call)?(_directImport)?(_deferredImport)?(_mangleableNs)?(_moduleExportsAccess)?(?:_asiSafe(\\d))?__$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/ConcatenationScope.js",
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
        index: 11808usize,
        id: "74703c5f9ad79422",
        pattern: "^\\/((?:\\\\\\/|[^/])+)\\/([dgimuvys]*)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/exec/commands/src/regexpCommand.ts",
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
        index: 8613usize,
        id: "e3b16b0b900e40e2",
        pattern: "^\"((?:[^\"\\\\]|\\\\.)*)\"$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/TypeScript/blob/5739027c9a7df24e27123f453a50c011b37717b6/Herebyfile.mjs",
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
        index: 10639usize,
        id: "604662be08a6c502",
        pattern: "^@(since|proposed|deprecated)(.*)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/TypeScript/blob/5739027c9a7df24e27123f453a50c011b37717b6/tsc/internal/lsp/lsproto/_generate/generate.mts",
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
        index: 12623usize,
        id: "ebcb8691d5b24464",
        pattern: "^https:\\/\\/npm\\.pkg\\.github\\.com\\/download\\/(?:@[^/]+)\\/(?:[^/]+)\\/(?:[^/]+)\\/(?:[0-9a-f]+)(?:#|$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-core/sources/LegacyMigrationResolver.ts",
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
        index: 11827usize,
        id: "acc08506531840f4",
        pattern: "^\\/\\*[\\s\\S]*?(?:\\*\\/|$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/manual/resources/prettify.js",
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
        index: 10580usize,
        id: "f0edc0689217189f",
        pattern: "^<\\!--[\\s\\S]*?(?:-\\->|$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/manual/resources/prettify.js",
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
        index: 8655usize,
        id: "835af8d69ed8f482",
        pattern: "^#![^\\r\\n\\u2028\\u2029]*(?:\\r\\n|[\\r\\n\\u2028\\u2029])?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/utils.ts",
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
        index: 10555usize,
        id: "f5a0c4d0cab4b21e",
        pattern: "^<!--\\s*prettier-ignore(?:-(start|end))?\\s*-->$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-markdown/utilities.js",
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
        index: 11757usize,
        id: "7dd221fa4fdc5f87",
        pattern: "^\\*\\s*@(?:format|prettier)\\s*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-css/massage-ast/index.js",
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
        index: 11733usize,
        id: "9259a7ecd09454cd",
        pattern: "^\\(\\s*(?:without|with)\\s*:.+\\)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-css/parser-postcss.js",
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
        index: 10657usize,
        id: "be95de9b306c3465",
        pattern: "^@\\\"(?:[^\\\"]|\\\"\\\")*(?:\\\"|$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/manual/resources/prettify.js",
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
        index: 11833usize,
        id: "642cc09eb6daaab1",
        pattern: "^\\/\\/\\/?\\s*@(ts-expect-error|ts-ignore)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/TypeScript/blob/5739027c9a7df24e27123f453a50c011b37717b6/packages/typescript/src/ast/scanner.ts",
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
        index: 10319usize,
        id: "8eb18cb85af2841f",
        pattern: "^---\\r?\\n([\\s\\S]*?)\\r?\\n---(?:\\r?\\n|$)([\\s\\S]*)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/.agents/evals/load-evals.ts",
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
        index: 10318usize,
        id: "8674ad3ecbc75ef8",
        pattern: "^---\\r?\\n([\\s\\S]*?)\\r?\\n---(?:\\r?\\n|$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/.changeset/changeset-validate.mjs",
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
        index: 10560usize,
        id: "b1f75b6c2887560d",
        pattern: "^<!\\w[^>]*(?:>|$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/manual/resources/prettify.js",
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
        index: 8617usize,
        id: "43b4cc046178ef15",
        pattern: "^\"(?:\\.{0,2}\\/|[a-zA-Z][\\w+.-]*:)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/RuntimeTemplate.js",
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
        index: 8671usize,
        id: "e91ec7f7a13a9471",
        pattern: "^#(?:(?:define|e(?:l|nd)if|else|error|ifn?def|include|line|pragma|undef|warning)\\b|[^\\r\\n]*)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/manual/resources/prettify.js",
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
        index: 8673usize,
        id: "e61d710c29707d6f",
        pattern: "^#(?:[\\da-f]{3,4}|[\\da-f]{6}|[\\da-f]{8})$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/syntax.js",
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
        index: 9802usize,
        id: "8ba0128617e9a81d",
        pattern: "^([^@][^/]*)\\/|^(@[^/]+\\/[^/]+)\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/utils.ts",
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
        index: 9160usize,
        id: "62a2bc050a10c37e",
        pattern: "^(?:[a-z]:[\\\\/]|[/\\\\]{2}[^/\\\\])",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/lockfile/to-pnp/src/packageMap.ts",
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
        index: 9059usize,
        id: "b8eb8f87dc2ad0d3",
        pattern: "^(?:.+?Pattern|RestElement|SpreadProperty|ExperimentalRestProperty|Property)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/prefer-const.js",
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
        index: 11246usize,
        id: "06e606273fcdf102",
        pattern: "^[\\d ]+$|^[A-Fa-f0-9]{64,64}$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/lib/utils/read-user-info.js",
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
        index: 9221usize,
        id: "30087d0147aa5c57",
        pattern: "^(?:\\s*(<[\\w\\W]+>)[^>]*|#([\\w-]+))$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jquery/jquery/blob/71c0dd14927c41d1aab5ce5ef2687d7808a4186b/src/core/init.js",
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
        index: 9140usize,
        id: "d399f04a6fcab32a",
        pattern: "^(?:[@_]?[A-Z]+[a-z][A-Za-z_$@0-9]*|\\w+_t\\b)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/manual/resources/prettify.js",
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
        index: 9081usize,
        id: "7109d7b54d9ba9f8",
        pattern: "^(?:>?\\s*\\d+\\s+\\|.*|\\s+\\|\\s*\\^.*)\\r?\\n",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/client/overlay.ts",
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
        index: 9176usize,
        id: "b26ab363dd2a296d",
        pattern: "^(?:\\.{0,2}\\/|[a-zA-Z][\\w+.-]*:)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/esm/ModuleChunkLoadingRuntimeModule.js",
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
        index: 9009usize,
        id: "0a3d4c443a0ff438",
        pattern: "^(?:#([\\w-]+)|(\\.?[a-z][\\w-]*))$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jquery/jquery/blob/71c0dd14927c41d1aab5ce5ef2687d7808a4186b/src/selector.js",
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
        index: 9165usize,
        id: "f5ea9b120c3d8f4e",
        pattern: "^(?:\\\"[^\\\"]*\\\"?|\\'[^\\']*\\'?)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/manual/resources/prettify.js",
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
        index: 9232usize,
        id: "896acf741d555cf7",
        pattern: "^(?:\\{[\\w\\W]*\\}|\\[[\\w\\W]*\\])$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jquery/jquery/blob/71c0dd14927c41d1aab5ce5ef2687d7808a4186b/src/data.js",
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
        index: 9012usize,
        id: "e28d34c99a845765",
        pattern: "^(?:'.*'|\".*\"|`.*`)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/importAnalysis.ts",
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
        index: 9166usize,
        id: "03acaf7991fd41aa",
        pattern: "^(?:\\'(?:[^\\\\\\'\\r\\n]|\\\\.)*(?:\\'|$)|\\\"(?:[^\\\\\\\"\\r\\n]|\\\\.)*(?:\\\"|$))",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/manual/resources/prettify.js",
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
    fn setup_native_fd5d68bc0928c9e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FD5D68BC0928C9E5,
        GROUP_NAME,
        "count_javascript_webpack_module_reference_d_fd5d68bc0928c9e5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fd5d68bc0928c9e5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fd5d68bc0928c9e5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fd5d68bc0928c9e5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fd5d68bc0928c9e5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fd5d68bc0928c9e5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fd5d68bc0928c9e5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fd5d68bc0928c9e5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fd5d68bc0928c9e5)]
    #[bench::space_run(args = (8usize), setup = setup_native_fd5d68bc0928c9e5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fd5d68bc0928c9e5)]
    #[bench::alternating(args = (10usize), setup = setup_native_fd5d68bc0928c9e5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fd5d68bc0928c9e5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fd5d68bc0928c9e5)]
    fn native_fd5d68bc0928c9e5(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fd5d68bc0928c9e5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fd5d68bc0928c9e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FD5D68BC0928C9E5,
        GROUP_NAME,
        "count_rust_webpack_module_reference_d_fd5d68bc0928c9e5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fd5d68bc0928c9e5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fd5d68bc0928c9e5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fd5d68bc0928c9e5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fd5d68bc0928c9e5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fd5d68bc0928c9e5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fd5d68bc0928c9e5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fd5d68bc0928c9e5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fd5d68bc0928c9e5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fd5d68bc0928c9e5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fd5d68bc0928c9e5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fd5d68bc0928c9e5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fd5d68bc0928c9e5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fd5d68bc0928c9e5)]
    fn rust_fd5d68bc0928c9e5(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fd5d68bc0928c9e5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fd5d68bc0928c9e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FD5D68BC0928C9E5,
        GROUP_NAME,
        "count_rust_webpack_module_reference_d_fd5d68bc0928c9e5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fd5d68bc0928c9e5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fd5d68bc0928c9e5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fd5d68bc0928c9e5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fd5d68bc0928c9e5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fd5d68bc0928c9e5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fd5d68bc0928c9e5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fd5d68bc0928c9e5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fd5d68bc0928c9e5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fd5d68bc0928c9e5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fd5d68bc0928c9e5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fd5d68bc0928c9e5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fd5d68bc0928c9e5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fd5d68bc0928c9e5)]
    fn reference_fd5d68bc0928c9e5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fd5d68bc0928c9e5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_74703c5f9ad79422(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_74703C5F9AD79422,
        GROUP_NAME,
        "count_rust_dgimuvys_74703c5f9ad79422"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_74703c5f9ad79422)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_74703c5f9ad79422)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_74703c5f9ad79422)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_74703c5f9ad79422)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_74703c5f9ad79422)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_74703c5f9ad79422)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_74703c5f9ad79422)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_74703c5f9ad79422)]
    #[bench::space_run(args = (8usize), setup = setup_rust_74703c5f9ad79422)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_74703c5f9ad79422)]
    #[bench::alternating(args = (10usize), setup = setup_rust_74703c5f9ad79422)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_74703c5f9ad79422)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_74703c5f9ad79422)]
    fn rust_74703c5f9ad79422(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_74703c5f9ad79422"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_74703c5f9ad79422(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_74703C5F9AD79422,
        GROUP_NAME,
        "count_rust_dgimuvys_74703c5f9ad79422"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_74703c5f9ad79422)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_74703c5f9ad79422)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_74703c5f9ad79422)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_74703c5f9ad79422)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_74703c5f9ad79422)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_74703c5f9ad79422)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_74703c5f9ad79422)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_74703c5f9ad79422)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_74703c5f9ad79422)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_74703c5f9ad79422)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_74703c5f9ad79422)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_74703c5f9ad79422)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_74703c5f9ad79422)]
    fn reference_74703c5f9ad79422(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_74703c5f9ad79422"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e3b16b0b900e40e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E3B16B0B900E40E2,
        GROUP_NAME,
        "count_javascript_pattern_e3b16b0b900e40e2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e3b16b0b900e40e2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e3b16b0b900e40e2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e3b16b0b900e40e2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e3b16b0b900e40e2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e3b16b0b900e40e2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e3b16b0b900e40e2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e3b16b0b900e40e2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e3b16b0b900e40e2)]
    #[bench::space_run(args = (8usize), setup = setup_native_e3b16b0b900e40e2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e3b16b0b900e40e2)]
    #[bench::alternating(args = (10usize), setup = setup_native_e3b16b0b900e40e2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e3b16b0b900e40e2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e3b16b0b900e40e2)]
    fn native_e3b16b0b900e40e2(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e3b16b0b900e40e2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e3b16b0b900e40e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E3B16B0B900E40E2,
        GROUP_NAME,
        "count_rust_pattern_e3b16b0b900e40e2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e3b16b0b900e40e2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e3b16b0b900e40e2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e3b16b0b900e40e2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e3b16b0b900e40e2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e3b16b0b900e40e2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e3b16b0b900e40e2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e3b16b0b900e40e2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e3b16b0b900e40e2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e3b16b0b900e40e2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e3b16b0b900e40e2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e3b16b0b900e40e2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e3b16b0b900e40e2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e3b16b0b900e40e2)]
    fn rust_e3b16b0b900e40e2(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e3b16b0b900e40e2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e3b16b0b900e40e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E3B16B0B900E40E2,
        GROUP_NAME,
        "count_rust_pattern_e3b16b0b900e40e2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e3b16b0b900e40e2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e3b16b0b900e40e2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e3b16b0b900e40e2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e3b16b0b900e40e2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e3b16b0b900e40e2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e3b16b0b900e40e2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e3b16b0b900e40e2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e3b16b0b900e40e2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e3b16b0b900e40e2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e3b16b0b900e40e2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e3b16b0b900e40e2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e3b16b0b900e40e2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e3b16b0b900e40e2)]
    fn reference_e3b16b0b900e40e2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e3b16b0b900e40e2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_604662be08a6c502(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_604662BE08A6C502,
        GROUP_NAME,
        "count_javascript_since_proposed_deprecated_604662be08a6c502"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_604662be08a6c502)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_604662be08a6c502)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_604662be08a6c502)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_604662be08a6c502)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_604662be08a6c502)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_604662be08a6c502)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_604662be08a6c502)]
    #[bench::zero_run(args = (7usize), setup = setup_native_604662be08a6c502)]
    #[bench::space_run(args = (8usize), setup = setup_native_604662be08a6c502)]
    #[bench::newline_run(args = (9usize), setup = setup_native_604662be08a6c502)]
    #[bench::alternating(args = (10usize), setup = setup_native_604662be08a6c502)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_604662be08a6c502)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_604662be08a6c502)]
    fn native_604662be08a6c502(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_604662be08a6c502"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_604662be08a6c502(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_604662BE08A6C502,
        GROUP_NAME,
        "count_rust_since_proposed_deprecated_604662be08a6c502"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_604662be08a6c502)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_604662be08a6c502)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_604662be08a6c502)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_604662be08a6c502)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_604662be08a6c502)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_604662be08a6c502)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_604662be08a6c502)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_604662be08a6c502)]
    #[bench::space_run(args = (8usize), setup = setup_rust_604662be08a6c502)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_604662be08a6c502)]
    #[bench::alternating(args = (10usize), setup = setup_rust_604662be08a6c502)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_604662be08a6c502)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_604662be08a6c502)]
    fn rust_604662be08a6c502(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_604662be08a6c502"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_604662be08a6c502(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_604662BE08A6C502,
        GROUP_NAME,
        "count_rust_since_proposed_deprecated_604662be08a6c502"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_604662be08a6c502)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_604662be08a6c502)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_604662be08a6c502)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_604662be08a6c502)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_604662be08a6c502)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_604662be08a6c502)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_604662be08a6c502)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_604662be08a6c502)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_604662be08a6c502)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_604662be08a6c502)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_604662be08a6c502)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_604662be08a6c502)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_604662be08a6c502)]
    fn reference_604662be08a6c502(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_604662be08a6c502"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ebcb8691d5b24464(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EBCB8691D5B24464,
        GROUP_NAME,
        "count_rust_https_npm_pkg_github_ebcb8691d5b24464"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ebcb8691d5b24464)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ebcb8691d5b24464)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ebcb8691d5b24464)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ebcb8691d5b24464)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ebcb8691d5b24464)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ebcb8691d5b24464)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ebcb8691d5b24464)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ebcb8691d5b24464)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ebcb8691d5b24464)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ebcb8691d5b24464)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ebcb8691d5b24464)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ebcb8691d5b24464)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ebcb8691d5b24464)]
    fn rust_ebcb8691d5b24464(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ebcb8691d5b24464"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ebcb8691d5b24464(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EBCB8691D5B24464,
        GROUP_NAME,
        "count_rust_https_npm_pkg_github_ebcb8691d5b24464"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ebcb8691d5b24464)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ebcb8691d5b24464)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ebcb8691d5b24464)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ebcb8691d5b24464)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ebcb8691d5b24464)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ebcb8691d5b24464)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ebcb8691d5b24464)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ebcb8691d5b24464)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ebcb8691d5b24464)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ebcb8691d5b24464)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ebcb8691d5b24464)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ebcb8691d5b24464)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ebcb8691d5b24464)]
    fn reference_ebcb8691d5b24464(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ebcb8691d5b24464"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_acc08506531840f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_ACC08506531840F4, GROUP_NAME, "count_rust_s_s_acc08506531840f4")]
    #[bench::empty(args = (0usize), setup = setup_rust_acc08506531840f4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_acc08506531840f4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_acc08506531840f4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_acc08506531840f4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_acc08506531840f4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_acc08506531840f4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_acc08506531840f4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_acc08506531840f4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_acc08506531840f4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_acc08506531840f4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_acc08506531840f4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_acc08506531840f4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_acc08506531840f4)]
    fn rust_acc08506531840f4(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_acc08506531840f4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_acc08506531840f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ACC08506531840F4,
        GROUP_NAME,
        "count_rust_s_s_acc08506531840f4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_acc08506531840f4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_acc08506531840f4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_acc08506531840f4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_acc08506531840f4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_acc08506531840f4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_acc08506531840f4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_acc08506531840f4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_acc08506531840f4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_acc08506531840f4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_acc08506531840f4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_acc08506531840f4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_acc08506531840f4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_acc08506531840f4)]
    fn reference_acc08506531840f4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_acc08506531840f4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f0edc0689217189f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F0EDC0689217189F, GROUP_NAME, "count_rust_s_s_f0edc0689217189f")]
    #[bench::empty(args = (0usize), setup = setup_rust_f0edc0689217189f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f0edc0689217189f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f0edc0689217189f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f0edc0689217189f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f0edc0689217189f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f0edc0689217189f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f0edc0689217189f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f0edc0689217189f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f0edc0689217189f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f0edc0689217189f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f0edc0689217189f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f0edc0689217189f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f0edc0689217189f)]
    fn rust_f0edc0689217189f(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f0edc0689217189f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f0edc0689217189f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F0EDC0689217189F,
        GROUP_NAME,
        "count_rust_s_s_f0edc0689217189f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f0edc0689217189f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f0edc0689217189f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f0edc0689217189f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f0edc0689217189f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f0edc0689217189f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f0edc0689217189f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f0edc0689217189f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f0edc0689217189f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f0edc0689217189f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f0edc0689217189f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f0edc0689217189f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f0edc0689217189f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f0edc0689217189f)]
    fn reference_f0edc0689217189f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f0edc0689217189f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_835af8d69ed8f482(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_835AF8D69ED8F482,
        GROUP_NAME,
        "count_rust_r_n_u2028_u2029_835af8d69ed8f482"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_835af8d69ed8f482)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_835af8d69ed8f482)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_835af8d69ed8f482)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_835af8d69ed8f482)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_835af8d69ed8f482)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_835af8d69ed8f482)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_835af8d69ed8f482)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_835af8d69ed8f482)]
    #[bench::space_run(args = (8usize), setup = setup_rust_835af8d69ed8f482)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_835af8d69ed8f482)]
    #[bench::alternating(args = (10usize), setup = setup_rust_835af8d69ed8f482)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_835af8d69ed8f482)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_835af8d69ed8f482)]
    fn rust_835af8d69ed8f482(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_835af8d69ed8f482"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_835af8d69ed8f482(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_835AF8D69ED8F482,
        GROUP_NAME,
        "count_rust_r_n_u2028_u2029_835af8d69ed8f482"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_835af8d69ed8f482)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_835af8d69ed8f482)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_835af8d69ed8f482)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_835af8d69ed8f482)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_835af8d69ed8f482)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_835af8d69ed8f482)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_835af8d69ed8f482)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_835af8d69ed8f482)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_835af8d69ed8f482)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_835af8d69ed8f482)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_835af8d69ed8f482)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_835af8d69ed8f482)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_835af8d69ed8f482)]
    fn reference_835af8d69ed8f482(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_835af8d69ed8f482"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f5a0c4d0cab4b21e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F5A0C4D0CAB4B21E,
        GROUP_NAME,
        "count_javascript_s_prettier_ignore_start_f5a0c4d0cab4b21e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f5a0c4d0cab4b21e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f5a0c4d0cab4b21e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f5a0c4d0cab4b21e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f5a0c4d0cab4b21e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f5a0c4d0cab4b21e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f5a0c4d0cab4b21e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f5a0c4d0cab4b21e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f5a0c4d0cab4b21e)]
    #[bench::space_run(args = (8usize), setup = setup_native_f5a0c4d0cab4b21e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f5a0c4d0cab4b21e)]
    #[bench::alternating(args = (10usize), setup = setup_native_f5a0c4d0cab4b21e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f5a0c4d0cab4b21e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f5a0c4d0cab4b21e)]
    fn native_f5a0c4d0cab4b21e(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f5a0c4d0cab4b21e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f5a0c4d0cab4b21e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F5A0C4D0CAB4B21E,
        GROUP_NAME,
        "count_rust_s_prettier_ignore_start_f5a0c4d0cab4b21e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f5a0c4d0cab4b21e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f5a0c4d0cab4b21e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f5a0c4d0cab4b21e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f5a0c4d0cab4b21e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f5a0c4d0cab4b21e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f5a0c4d0cab4b21e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f5a0c4d0cab4b21e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f5a0c4d0cab4b21e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f5a0c4d0cab4b21e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f5a0c4d0cab4b21e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f5a0c4d0cab4b21e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f5a0c4d0cab4b21e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f5a0c4d0cab4b21e)]
    fn rust_f5a0c4d0cab4b21e(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f5a0c4d0cab4b21e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f5a0c4d0cab4b21e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F5A0C4D0CAB4B21E,
        GROUP_NAME,
        "count_rust_s_prettier_ignore_start_f5a0c4d0cab4b21e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f5a0c4d0cab4b21e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f5a0c4d0cab4b21e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f5a0c4d0cab4b21e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f5a0c4d0cab4b21e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f5a0c4d0cab4b21e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f5a0c4d0cab4b21e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f5a0c4d0cab4b21e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f5a0c4d0cab4b21e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f5a0c4d0cab4b21e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f5a0c4d0cab4b21e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f5a0c4d0cab4b21e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f5a0c4d0cab4b21e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f5a0c4d0cab4b21e)]
    fn reference_f5a0c4d0cab4b21e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f5a0c4d0cab4b21e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7dd221fa4fdc5f87(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7DD221FA4FDC5F87,
        GROUP_NAME,
        "count_javascript_s_format_prettier_s_7dd221fa4fdc5f87"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7dd221fa4fdc5f87)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7dd221fa4fdc5f87)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7dd221fa4fdc5f87)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7dd221fa4fdc5f87)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7dd221fa4fdc5f87)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7dd221fa4fdc5f87)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7dd221fa4fdc5f87)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7dd221fa4fdc5f87)]
    #[bench::space_run(args = (8usize), setup = setup_native_7dd221fa4fdc5f87)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7dd221fa4fdc5f87)]
    #[bench::alternating(args = (10usize), setup = setup_native_7dd221fa4fdc5f87)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7dd221fa4fdc5f87)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7dd221fa4fdc5f87)]
    fn native_7dd221fa4fdc5f87(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7dd221fa4fdc5f87"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7dd221fa4fdc5f87(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7DD221FA4FDC5F87,
        GROUP_NAME,
        "count_rust_s_format_prettier_s_7dd221fa4fdc5f87"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7dd221fa4fdc5f87)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7dd221fa4fdc5f87)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7dd221fa4fdc5f87)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7dd221fa4fdc5f87)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7dd221fa4fdc5f87)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7dd221fa4fdc5f87)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7dd221fa4fdc5f87)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7dd221fa4fdc5f87)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7dd221fa4fdc5f87)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7dd221fa4fdc5f87)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7dd221fa4fdc5f87)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7dd221fa4fdc5f87)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7dd221fa4fdc5f87)]
    fn rust_7dd221fa4fdc5f87(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7dd221fa4fdc5f87"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7dd221fa4fdc5f87(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7DD221FA4FDC5F87,
        GROUP_NAME,
        "count_rust_s_format_prettier_s_7dd221fa4fdc5f87"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7dd221fa4fdc5f87)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7dd221fa4fdc5f87)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7dd221fa4fdc5f87)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7dd221fa4fdc5f87)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7dd221fa4fdc5f87)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7dd221fa4fdc5f87)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7dd221fa4fdc5f87)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7dd221fa4fdc5f87)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7dd221fa4fdc5f87)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7dd221fa4fdc5f87)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7dd221fa4fdc5f87)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7dd221fa4fdc5f87)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7dd221fa4fdc5f87)]
    fn reference_7dd221fa4fdc5f87(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7dd221fa4fdc5f87"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9259a7ecd09454cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9259A7ECD09454CD,
        GROUP_NAME,
        "count_javascript_s_without_with_s_9259a7ecd09454cd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9259a7ecd09454cd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9259a7ecd09454cd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9259a7ecd09454cd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9259a7ecd09454cd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9259a7ecd09454cd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9259a7ecd09454cd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9259a7ecd09454cd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9259a7ecd09454cd)]
    #[bench::space_run(args = (8usize), setup = setup_native_9259a7ecd09454cd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9259a7ecd09454cd)]
    #[bench::alternating(args = (10usize), setup = setup_native_9259a7ecd09454cd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9259a7ecd09454cd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9259a7ecd09454cd)]
    fn native_9259a7ecd09454cd(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9259a7ecd09454cd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9259a7ecd09454cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9259A7ECD09454CD,
        GROUP_NAME,
        "count_rust_s_without_with_s_9259a7ecd09454cd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9259a7ecd09454cd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9259a7ecd09454cd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9259a7ecd09454cd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9259a7ecd09454cd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9259a7ecd09454cd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9259a7ecd09454cd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9259a7ecd09454cd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9259a7ecd09454cd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9259a7ecd09454cd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9259a7ecd09454cd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9259a7ecd09454cd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9259a7ecd09454cd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9259a7ecd09454cd)]
    fn rust_9259a7ecd09454cd(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9259a7ecd09454cd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9259a7ecd09454cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9259A7ECD09454CD,
        GROUP_NAME,
        "count_rust_s_without_with_s_9259a7ecd09454cd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9259a7ecd09454cd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9259a7ecd09454cd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9259a7ecd09454cd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9259a7ecd09454cd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9259a7ecd09454cd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9259a7ecd09454cd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9259a7ecd09454cd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9259a7ecd09454cd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9259a7ecd09454cd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9259a7ecd09454cd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9259a7ecd09454cd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9259a7ecd09454cd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9259a7ecd09454cd)]
    fn reference_9259a7ecd09454cd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9259a7ecd09454cd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_be95de9b306c3465(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BE95DE9B306C3465,
        GROUP_NAME,
        "count_rust_pattern_be95de9b306c3465"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_be95de9b306c3465)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_be95de9b306c3465)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_be95de9b306c3465)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_be95de9b306c3465)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_be95de9b306c3465)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_be95de9b306c3465)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_be95de9b306c3465)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_be95de9b306c3465)]
    #[bench::space_run(args = (8usize), setup = setup_rust_be95de9b306c3465)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_be95de9b306c3465)]
    #[bench::alternating(args = (10usize), setup = setup_rust_be95de9b306c3465)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_be95de9b306c3465)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_be95de9b306c3465)]
    fn rust_be95de9b306c3465(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_be95de9b306c3465"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_be95de9b306c3465(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BE95DE9B306C3465,
        GROUP_NAME,
        "count_rust_pattern_be95de9b306c3465"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_be95de9b306c3465)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_be95de9b306c3465)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_be95de9b306c3465)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_be95de9b306c3465)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_be95de9b306c3465)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_be95de9b306c3465)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_be95de9b306c3465)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_be95de9b306c3465)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_be95de9b306c3465)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_be95de9b306c3465)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_be95de9b306c3465)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_be95de9b306c3465)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_be95de9b306c3465)]
    fn reference_be95de9b306c3465(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_be95de9b306c3465"
        );
        std::hint::black_box(result)
    }
    fn setup_native_642cc09eb6daaab1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_642CC09EB6DAAAB1,
        GROUP_NAME,
        "count_javascript_s_ts_expect_error_642cc09eb6daaab1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_642cc09eb6daaab1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_642cc09eb6daaab1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_642cc09eb6daaab1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_642cc09eb6daaab1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_642cc09eb6daaab1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_642cc09eb6daaab1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_642cc09eb6daaab1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_642cc09eb6daaab1)]
    #[bench::space_run(args = (8usize), setup = setup_native_642cc09eb6daaab1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_642cc09eb6daaab1)]
    #[bench::alternating(args = (10usize), setup = setup_native_642cc09eb6daaab1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_642cc09eb6daaab1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_642cc09eb6daaab1)]
    fn native_642cc09eb6daaab1(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_642cc09eb6daaab1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_642cc09eb6daaab1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_642CC09EB6DAAAB1,
        GROUP_NAME,
        "count_rust_s_ts_expect_error_642cc09eb6daaab1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_642cc09eb6daaab1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_642cc09eb6daaab1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_642cc09eb6daaab1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_642cc09eb6daaab1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_642cc09eb6daaab1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_642cc09eb6daaab1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_642cc09eb6daaab1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_642cc09eb6daaab1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_642cc09eb6daaab1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_642cc09eb6daaab1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_642cc09eb6daaab1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_642cc09eb6daaab1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_642cc09eb6daaab1)]
    fn rust_642cc09eb6daaab1(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_642cc09eb6daaab1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_642cc09eb6daaab1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_642CC09EB6DAAAB1,
        GROUP_NAME,
        "count_rust_s_ts_expect_error_642cc09eb6daaab1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_642cc09eb6daaab1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_642cc09eb6daaab1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_642cc09eb6daaab1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_642cc09eb6daaab1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_642cc09eb6daaab1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_642cc09eb6daaab1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_642cc09eb6daaab1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_642cc09eb6daaab1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_642cc09eb6daaab1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_642cc09eb6daaab1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_642cc09eb6daaab1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_642cc09eb6daaab1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_642cc09eb6daaab1)]
    fn reference_642cc09eb6daaab1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_642cc09eb6daaab1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8eb18cb85af2841f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8EB18CB85AF2841F,
        GROUP_NAME,
        "count_javascript_r_n_s_s_8eb18cb85af2841f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8eb18cb85af2841f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8eb18cb85af2841f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8eb18cb85af2841f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8eb18cb85af2841f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8eb18cb85af2841f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8eb18cb85af2841f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8eb18cb85af2841f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8eb18cb85af2841f)]
    #[bench::space_run(args = (8usize), setup = setup_native_8eb18cb85af2841f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8eb18cb85af2841f)]
    #[bench::alternating(args = (10usize), setup = setup_native_8eb18cb85af2841f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8eb18cb85af2841f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8eb18cb85af2841f)]
    fn native_8eb18cb85af2841f(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8eb18cb85af2841f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8eb18cb85af2841f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8EB18CB85AF2841F,
        GROUP_NAME,
        "count_rust_r_n_s_s_8eb18cb85af2841f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8eb18cb85af2841f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8eb18cb85af2841f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8eb18cb85af2841f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8eb18cb85af2841f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8eb18cb85af2841f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8eb18cb85af2841f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8eb18cb85af2841f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8eb18cb85af2841f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8eb18cb85af2841f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8eb18cb85af2841f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8eb18cb85af2841f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8eb18cb85af2841f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8eb18cb85af2841f)]
    fn rust_8eb18cb85af2841f(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8eb18cb85af2841f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8eb18cb85af2841f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8EB18CB85AF2841F,
        GROUP_NAME,
        "count_rust_r_n_s_s_8eb18cb85af2841f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8eb18cb85af2841f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8eb18cb85af2841f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8eb18cb85af2841f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8eb18cb85af2841f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8eb18cb85af2841f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8eb18cb85af2841f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8eb18cb85af2841f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8eb18cb85af2841f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8eb18cb85af2841f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8eb18cb85af2841f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8eb18cb85af2841f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8eb18cb85af2841f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8eb18cb85af2841f)]
    fn reference_8eb18cb85af2841f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8eb18cb85af2841f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8674ad3ecbc75ef8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8674AD3ECBC75EF8,
        GROUP_NAME,
        "count_javascript_r_n_s_s_8674ad3ecbc75ef8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8674ad3ecbc75ef8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8674ad3ecbc75ef8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8674ad3ecbc75ef8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8674ad3ecbc75ef8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8674ad3ecbc75ef8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8674ad3ecbc75ef8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8674ad3ecbc75ef8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8674ad3ecbc75ef8)]
    #[bench::space_run(args = (8usize), setup = setup_native_8674ad3ecbc75ef8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8674ad3ecbc75ef8)]
    #[bench::alternating(args = (10usize), setup = setup_native_8674ad3ecbc75ef8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8674ad3ecbc75ef8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8674ad3ecbc75ef8)]
    fn native_8674ad3ecbc75ef8(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8674ad3ecbc75ef8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8674ad3ecbc75ef8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8674AD3ECBC75EF8,
        GROUP_NAME,
        "count_rust_r_n_s_s_8674ad3ecbc75ef8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8674ad3ecbc75ef8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8674ad3ecbc75ef8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8674ad3ecbc75ef8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8674ad3ecbc75ef8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8674ad3ecbc75ef8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8674ad3ecbc75ef8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8674ad3ecbc75ef8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8674ad3ecbc75ef8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8674ad3ecbc75ef8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8674ad3ecbc75ef8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8674ad3ecbc75ef8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8674ad3ecbc75ef8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8674ad3ecbc75ef8)]
    fn rust_8674ad3ecbc75ef8(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8674ad3ecbc75ef8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8674ad3ecbc75ef8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8674AD3ECBC75EF8,
        GROUP_NAME,
        "count_rust_r_n_s_s_8674ad3ecbc75ef8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8674ad3ecbc75ef8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8674ad3ecbc75ef8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8674ad3ecbc75ef8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8674ad3ecbc75ef8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8674ad3ecbc75ef8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8674ad3ecbc75ef8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8674ad3ecbc75ef8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8674ad3ecbc75ef8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8674ad3ecbc75ef8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8674ad3ecbc75ef8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8674ad3ecbc75ef8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8674ad3ecbc75ef8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8674ad3ecbc75ef8)]
    fn reference_8674ad3ecbc75ef8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8674ad3ecbc75ef8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b1f75b6c2887560d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B1F75B6C2887560D,
        GROUP_NAME,
        "count_javascript_w_b1f75b6c2887560d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b1f75b6c2887560d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b1f75b6c2887560d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b1f75b6c2887560d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b1f75b6c2887560d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b1f75b6c2887560d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b1f75b6c2887560d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b1f75b6c2887560d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b1f75b6c2887560d)]
    #[bench::space_run(args = (8usize), setup = setup_native_b1f75b6c2887560d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b1f75b6c2887560d)]
    #[bench::alternating(args = (10usize), setup = setup_native_b1f75b6c2887560d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b1f75b6c2887560d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b1f75b6c2887560d)]
    fn native_b1f75b6c2887560d(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b1f75b6c2887560d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b1f75b6c2887560d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B1F75B6C2887560D, GROUP_NAME, "count_rust_w_b1f75b6c2887560d")]
    #[bench::empty(args = (0usize), setup = setup_rust_b1f75b6c2887560d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b1f75b6c2887560d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b1f75b6c2887560d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b1f75b6c2887560d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b1f75b6c2887560d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b1f75b6c2887560d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b1f75b6c2887560d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b1f75b6c2887560d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b1f75b6c2887560d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b1f75b6c2887560d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b1f75b6c2887560d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b1f75b6c2887560d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b1f75b6c2887560d)]
    fn rust_b1f75b6c2887560d(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b1f75b6c2887560d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b1f75b6c2887560d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B1F75B6C2887560D,
        GROUP_NAME,
        "count_rust_w_b1f75b6c2887560d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b1f75b6c2887560d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b1f75b6c2887560d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b1f75b6c2887560d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b1f75b6c2887560d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b1f75b6c2887560d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b1f75b6c2887560d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b1f75b6c2887560d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b1f75b6c2887560d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b1f75b6c2887560d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b1f75b6c2887560d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b1f75b6c2887560d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b1f75b6c2887560d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b1f75b6c2887560d)]
    fn reference_b1f75b6c2887560d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b1f75b6c2887560d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_43b4cc046178ef15(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_43B4CC046178EF15,
        GROUP_NAME,
        "count_javascript_0_2_a_za_43b4cc046178ef15"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_43b4cc046178ef15)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_43b4cc046178ef15)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_43b4cc046178ef15)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_43b4cc046178ef15)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_43b4cc046178ef15)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_43b4cc046178ef15)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_43b4cc046178ef15)]
    #[bench::zero_run(args = (7usize), setup = setup_native_43b4cc046178ef15)]
    #[bench::space_run(args = (8usize), setup = setup_native_43b4cc046178ef15)]
    #[bench::newline_run(args = (9usize), setup = setup_native_43b4cc046178ef15)]
    #[bench::alternating(args = (10usize), setup = setup_native_43b4cc046178ef15)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_43b4cc046178ef15)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_43b4cc046178ef15)]
    fn native_43b4cc046178ef15(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_43b4cc046178ef15"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_43b4cc046178ef15(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_43B4CC046178EF15,
        GROUP_NAME,
        "count_rust_0_2_a_za_43b4cc046178ef15"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_43b4cc046178ef15)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_43b4cc046178ef15)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_43b4cc046178ef15)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_43b4cc046178ef15)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_43b4cc046178ef15)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_43b4cc046178ef15)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_43b4cc046178ef15)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_43b4cc046178ef15)]
    #[bench::space_run(args = (8usize), setup = setup_rust_43b4cc046178ef15)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_43b4cc046178ef15)]
    #[bench::alternating(args = (10usize), setup = setup_rust_43b4cc046178ef15)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_43b4cc046178ef15)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_43b4cc046178ef15)]
    fn rust_43b4cc046178ef15(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_43b4cc046178ef15"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_43b4cc046178ef15(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_43B4CC046178EF15,
        GROUP_NAME,
        "count_rust_0_2_a_za_43b4cc046178ef15"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_43b4cc046178ef15)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_43b4cc046178ef15)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_43b4cc046178ef15)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_43b4cc046178ef15)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_43b4cc046178ef15)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_43b4cc046178ef15)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_43b4cc046178ef15)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_43b4cc046178ef15)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_43b4cc046178ef15)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_43b4cc046178ef15)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_43b4cc046178ef15)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_43b4cc046178ef15)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_43b4cc046178ef15)]
    fn reference_43b4cc046178ef15(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_43b4cc046178ef15"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e91ec7f7a13a9471(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E91EC7F7A13A9471,
        GROUP_NAME,
        "count_javascript_define_e_l_nd_e91ec7f7a13a9471"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e91ec7f7a13a9471)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e91ec7f7a13a9471)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e91ec7f7a13a9471)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e91ec7f7a13a9471)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e91ec7f7a13a9471)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e91ec7f7a13a9471)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e91ec7f7a13a9471)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e91ec7f7a13a9471)]
    #[bench::space_run(args = (8usize), setup = setup_native_e91ec7f7a13a9471)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e91ec7f7a13a9471)]
    #[bench::alternating(args = (10usize), setup = setup_native_e91ec7f7a13a9471)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e91ec7f7a13a9471)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e91ec7f7a13a9471)]
    fn native_e91ec7f7a13a9471(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e91ec7f7a13a9471"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e91ec7f7a13a9471(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E91EC7F7A13A9471,
        GROUP_NAME,
        "count_rust_define_e_l_nd_e91ec7f7a13a9471"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e91ec7f7a13a9471)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e91ec7f7a13a9471)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e91ec7f7a13a9471)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e91ec7f7a13a9471)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e91ec7f7a13a9471)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e91ec7f7a13a9471)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e91ec7f7a13a9471)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e91ec7f7a13a9471)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e91ec7f7a13a9471)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e91ec7f7a13a9471)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e91ec7f7a13a9471)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e91ec7f7a13a9471)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e91ec7f7a13a9471)]
    fn rust_e91ec7f7a13a9471(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e91ec7f7a13a9471"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e91ec7f7a13a9471(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E91EC7F7A13A9471,
        GROUP_NAME,
        "count_rust_define_e_l_nd_e91ec7f7a13a9471"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e91ec7f7a13a9471)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e91ec7f7a13a9471)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e91ec7f7a13a9471)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e91ec7f7a13a9471)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e91ec7f7a13a9471)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e91ec7f7a13a9471)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e91ec7f7a13a9471)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e91ec7f7a13a9471)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e91ec7f7a13a9471)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e91ec7f7a13a9471)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e91ec7f7a13a9471)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e91ec7f7a13a9471)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e91ec7f7a13a9471)]
    fn reference_e91ec7f7a13a9471(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e91ec7f7a13a9471"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e61d710c29707d6f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E61D710C29707D6F,
        GROUP_NAME,
        "count_javascript_da_f_3_4_e61d710c29707d6f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e61d710c29707d6f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e61d710c29707d6f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e61d710c29707d6f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e61d710c29707d6f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e61d710c29707d6f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e61d710c29707d6f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e61d710c29707d6f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e61d710c29707d6f)]
    #[bench::space_run(args = (8usize), setup = setup_native_e61d710c29707d6f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e61d710c29707d6f)]
    #[bench::alternating(args = (10usize), setup = setup_native_e61d710c29707d6f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e61d710c29707d6f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e61d710c29707d6f)]
    fn native_e61d710c29707d6f(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e61d710c29707d6f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e61d710c29707d6f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E61D710C29707D6F,
        GROUP_NAME,
        "count_rust_da_f_3_4_e61d710c29707d6f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e61d710c29707d6f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e61d710c29707d6f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e61d710c29707d6f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e61d710c29707d6f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e61d710c29707d6f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e61d710c29707d6f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e61d710c29707d6f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e61d710c29707d6f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e61d710c29707d6f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e61d710c29707d6f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e61d710c29707d6f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e61d710c29707d6f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e61d710c29707d6f)]
    fn rust_e61d710c29707d6f(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e61d710c29707d6f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e61d710c29707d6f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E61D710C29707D6F,
        GROUP_NAME,
        "count_rust_da_f_3_4_e61d710c29707d6f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e61d710c29707d6f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e61d710c29707d6f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e61d710c29707d6f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e61d710c29707d6f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e61d710c29707d6f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e61d710c29707d6f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e61d710c29707d6f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e61d710c29707d6f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e61d710c29707d6f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e61d710c29707d6f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e61d710c29707d6f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e61d710c29707d6f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e61d710c29707d6f)]
    fn reference_e61d710c29707d6f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e61d710c29707d6f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8ba0128617e9a81d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8BA0128617E9A81D,
        GROUP_NAME,
        "count_rust_pattern_8ba0128617e9a81d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8ba0128617e9a81d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8ba0128617e9a81d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8ba0128617e9a81d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8ba0128617e9a81d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8ba0128617e9a81d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8ba0128617e9a81d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8ba0128617e9a81d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8ba0128617e9a81d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8ba0128617e9a81d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8ba0128617e9a81d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8ba0128617e9a81d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8ba0128617e9a81d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8ba0128617e9a81d)]
    fn rust_8ba0128617e9a81d(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8ba0128617e9a81d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8ba0128617e9a81d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8BA0128617E9A81D,
        GROUP_NAME,
        "count_rust_pattern_8ba0128617e9a81d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8ba0128617e9a81d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8ba0128617e9a81d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8ba0128617e9a81d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8ba0128617e9a81d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8ba0128617e9a81d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8ba0128617e9a81d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8ba0128617e9a81d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8ba0128617e9a81d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8ba0128617e9a81d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8ba0128617e9a81d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8ba0128617e9a81d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8ba0128617e9a81d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8ba0128617e9a81d)]
    fn reference_8ba0128617e9a81d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8ba0128617e9a81d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_62a2bc050a10c37e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_62A2BC050A10C37E, GROUP_NAME, "count_rust_a_z_2_62a2bc050a10c37e")]
    #[bench::empty(args = (0usize), setup = setup_rust_62a2bc050a10c37e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_62a2bc050a10c37e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_62a2bc050a10c37e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_62a2bc050a10c37e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_62a2bc050a10c37e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_62a2bc050a10c37e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_62a2bc050a10c37e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_62a2bc050a10c37e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_62a2bc050a10c37e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_62a2bc050a10c37e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_62a2bc050a10c37e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_62a2bc050a10c37e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_62a2bc050a10c37e)]
    fn rust_62a2bc050a10c37e(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_62a2bc050a10c37e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_62a2bc050a10c37e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_62A2BC050A10C37E,
        GROUP_NAME,
        "count_rust_a_z_2_62a2bc050a10c37e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_62a2bc050a10c37e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_62a2bc050a10c37e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_62a2bc050a10c37e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_62a2bc050a10c37e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_62a2bc050a10c37e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_62a2bc050a10c37e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_62a2bc050a10c37e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_62a2bc050a10c37e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_62a2bc050a10c37e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_62a2bc050a10c37e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_62a2bc050a10c37e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_62a2bc050a10c37e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_62a2bc050a10c37e)]
    fn reference_62a2bc050a10c37e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_62a2bc050a10c37e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b8eb8f87dc2ad0d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B8EB8F87DC2AD0D3,
        GROUP_NAME,
        "count_javascript_pattern_restelement_spreadpr_b8eb8f87dc2ad0d3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b8eb8f87dc2ad0d3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b8eb8f87dc2ad0d3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b8eb8f87dc2ad0d3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b8eb8f87dc2ad0d3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b8eb8f87dc2ad0d3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b8eb8f87dc2ad0d3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b8eb8f87dc2ad0d3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b8eb8f87dc2ad0d3)]
    #[bench::space_run(args = (8usize), setup = setup_native_b8eb8f87dc2ad0d3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b8eb8f87dc2ad0d3)]
    #[bench::alternating(args = (10usize), setup = setup_native_b8eb8f87dc2ad0d3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b8eb8f87dc2ad0d3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b8eb8f87dc2ad0d3)]
    fn native_b8eb8f87dc2ad0d3(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b8eb8f87dc2ad0d3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b8eb8f87dc2ad0d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B8EB8F87DC2AD0D3,
        GROUP_NAME,
        "count_rust_pattern_restelement_spreadpr_b8eb8f87dc2ad0d3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b8eb8f87dc2ad0d3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b8eb8f87dc2ad0d3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b8eb8f87dc2ad0d3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b8eb8f87dc2ad0d3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b8eb8f87dc2ad0d3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b8eb8f87dc2ad0d3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b8eb8f87dc2ad0d3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b8eb8f87dc2ad0d3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b8eb8f87dc2ad0d3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b8eb8f87dc2ad0d3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b8eb8f87dc2ad0d3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b8eb8f87dc2ad0d3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b8eb8f87dc2ad0d3)]
    fn rust_b8eb8f87dc2ad0d3(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b8eb8f87dc2ad0d3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b8eb8f87dc2ad0d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B8EB8F87DC2AD0D3,
        GROUP_NAME,
        "count_rust_pattern_restelement_spreadpr_b8eb8f87dc2ad0d3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b8eb8f87dc2ad0d3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b8eb8f87dc2ad0d3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b8eb8f87dc2ad0d3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b8eb8f87dc2ad0d3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b8eb8f87dc2ad0d3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b8eb8f87dc2ad0d3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b8eb8f87dc2ad0d3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b8eb8f87dc2ad0d3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b8eb8f87dc2ad0d3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b8eb8f87dc2ad0d3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b8eb8f87dc2ad0d3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b8eb8f87dc2ad0d3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b8eb8f87dc2ad0d3)]
    fn reference_b8eb8f87dc2ad0d3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b8eb8f87dc2ad0d3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_06e606273fcdf102(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_06E606273FCDF102,
        GROUP_NAME,
        "count_javascript_d_a_fa_f0_06e606273fcdf102"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_06e606273fcdf102)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_06e606273fcdf102)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_06e606273fcdf102)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_06e606273fcdf102)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_06e606273fcdf102)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_06e606273fcdf102)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_06e606273fcdf102)]
    #[bench::zero_run(args = (7usize), setup = setup_native_06e606273fcdf102)]
    #[bench::space_run(args = (8usize), setup = setup_native_06e606273fcdf102)]
    #[bench::newline_run(args = (9usize), setup = setup_native_06e606273fcdf102)]
    #[bench::alternating(args = (10usize), setup = setup_native_06e606273fcdf102)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_06e606273fcdf102)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_06e606273fcdf102)]
    fn native_06e606273fcdf102(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_06e606273fcdf102"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_06e606273fcdf102(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_06E606273FCDF102,
        GROUP_NAME,
        "count_rust_d_a_fa_f0_06e606273fcdf102"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_06e606273fcdf102)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_06e606273fcdf102)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_06e606273fcdf102)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_06e606273fcdf102)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_06e606273fcdf102)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_06e606273fcdf102)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_06e606273fcdf102)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_06e606273fcdf102)]
    #[bench::space_run(args = (8usize), setup = setup_rust_06e606273fcdf102)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_06e606273fcdf102)]
    #[bench::alternating(args = (10usize), setup = setup_rust_06e606273fcdf102)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_06e606273fcdf102)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_06e606273fcdf102)]
    fn rust_06e606273fcdf102(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_06e606273fcdf102"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_06e606273fcdf102(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_06E606273FCDF102,
        GROUP_NAME,
        "count_rust_d_a_fa_f0_06e606273fcdf102"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_06e606273fcdf102)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_06e606273fcdf102)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_06e606273fcdf102)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_06e606273fcdf102)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_06e606273fcdf102)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_06e606273fcdf102)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_06e606273fcdf102)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_06e606273fcdf102)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_06e606273fcdf102)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_06e606273fcdf102)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_06e606273fcdf102)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_06e606273fcdf102)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_06e606273fcdf102)]
    fn reference_06e606273fcdf102(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_06e606273fcdf102"
        );
        std::hint::black_box(result)
    }
    fn setup_native_30087d0147aa5c57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_30087D0147AA5C57,
        GROUP_NAME,
        "count_javascript_s_w_w_w_30087d0147aa5c57"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_30087d0147aa5c57)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_30087d0147aa5c57)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_30087d0147aa5c57)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_30087d0147aa5c57)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_30087d0147aa5c57)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_30087d0147aa5c57)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_30087d0147aa5c57)]
    #[bench::zero_run(args = (7usize), setup = setup_native_30087d0147aa5c57)]
    #[bench::space_run(args = (8usize), setup = setup_native_30087d0147aa5c57)]
    #[bench::newline_run(args = (9usize), setup = setup_native_30087d0147aa5c57)]
    #[bench::alternating(args = (10usize), setup = setup_native_30087d0147aa5c57)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_30087d0147aa5c57)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_30087d0147aa5c57)]
    fn native_30087d0147aa5c57(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_30087d0147aa5c57"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_30087d0147aa5c57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_30087D0147AA5C57,
        GROUP_NAME,
        "count_rust_s_w_w_w_30087d0147aa5c57"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_30087d0147aa5c57)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_30087d0147aa5c57)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_30087d0147aa5c57)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_30087d0147aa5c57)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_30087d0147aa5c57)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_30087d0147aa5c57)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_30087d0147aa5c57)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_30087d0147aa5c57)]
    #[bench::space_run(args = (8usize), setup = setup_rust_30087d0147aa5c57)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_30087d0147aa5c57)]
    #[bench::alternating(args = (10usize), setup = setup_rust_30087d0147aa5c57)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_30087d0147aa5c57)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_30087d0147aa5c57)]
    fn rust_30087d0147aa5c57(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_30087d0147aa5c57"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_30087d0147aa5c57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_30087D0147AA5C57,
        GROUP_NAME,
        "count_rust_s_w_w_w_30087d0147aa5c57"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_30087d0147aa5c57)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_30087d0147aa5c57)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_30087d0147aa5c57)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_30087d0147aa5c57)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_30087d0147aa5c57)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_30087d0147aa5c57)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_30087d0147aa5c57)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_30087d0147aa5c57)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_30087d0147aa5c57)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_30087d0147aa5c57)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_30087d0147aa5c57)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_30087d0147aa5c57)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_30087d0147aa5c57)]
    fn reference_30087d0147aa5c57(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_30087d0147aa5c57"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d399f04a6fcab32a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D399F04A6FCAB32A,
        GROUP_NAME,
        "count_javascript_a_z_a_z_d399f04a6fcab32a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d399f04a6fcab32a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d399f04a6fcab32a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d399f04a6fcab32a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d399f04a6fcab32a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d399f04a6fcab32a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d399f04a6fcab32a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d399f04a6fcab32a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d399f04a6fcab32a)]
    #[bench::space_run(args = (8usize), setup = setup_native_d399f04a6fcab32a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d399f04a6fcab32a)]
    #[bench::alternating(args = (10usize), setup = setup_native_d399f04a6fcab32a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d399f04a6fcab32a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d399f04a6fcab32a)]
    fn native_d399f04a6fcab32a(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d399f04a6fcab32a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d399f04a6fcab32a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D399F04A6FCAB32A,
        GROUP_NAME,
        "count_rust_a_z_a_z_d399f04a6fcab32a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d399f04a6fcab32a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d399f04a6fcab32a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d399f04a6fcab32a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d399f04a6fcab32a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d399f04a6fcab32a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d399f04a6fcab32a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d399f04a6fcab32a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d399f04a6fcab32a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d399f04a6fcab32a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d399f04a6fcab32a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d399f04a6fcab32a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d399f04a6fcab32a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d399f04a6fcab32a)]
    fn rust_d399f04a6fcab32a(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d399f04a6fcab32a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d399f04a6fcab32a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D399F04A6FCAB32A,
        GROUP_NAME,
        "count_rust_a_z_a_z_d399f04a6fcab32a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d399f04a6fcab32a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d399f04a6fcab32a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d399f04a6fcab32a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d399f04a6fcab32a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d399f04a6fcab32a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d399f04a6fcab32a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d399f04a6fcab32a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d399f04a6fcab32a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d399f04a6fcab32a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d399f04a6fcab32a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d399f04a6fcab32a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d399f04a6fcab32a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d399f04a6fcab32a)]
    fn reference_d399f04a6fcab32a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d399f04a6fcab32a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7109d7b54d9ba9f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7109D7B54D9BA9F8,
        GROUP_NAME,
        "count_javascript_s_d_s_s_7109d7b54d9ba9f8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7109d7b54d9ba9f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7109d7b54d9ba9f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7109d7b54d9ba9f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7109d7b54d9ba9f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7109d7b54d9ba9f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7109d7b54d9ba9f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7109d7b54d9ba9f8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7109d7b54d9ba9f8)]
    #[bench::space_run(args = (8usize), setup = setup_native_7109d7b54d9ba9f8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7109d7b54d9ba9f8)]
    #[bench::alternating(args = (10usize), setup = setup_native_7109d7b54d9ba9f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7109d7b54d9ba9f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7109d7b54d9ba9f8)]
    fn native_7109d7b54d9ba9f8(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7109d7b54d9ba9f8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7109d7b54d9ba9f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7109D7B54D9BA9F8,
        GROUP_NAME,
        "count_rust_s_d_s_s_7109d7b54d9ba9f8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7109d7b54d9ba9f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7109d7b54d9ba9f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7109d7b54d9ba9f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7109d7b54d9ba9f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7109d7b54d9ba9f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7109d7b54d9ba9f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7109d7b54d9ba9f8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7109d7b54d9ba9f8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7109d7b54d9ba9f8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7109d7b54d9ba9f8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7109d7b54d9ba9f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7109d7b54d9ba9f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7109d7b54d9ba9f8)]
    fn rust_7109d7b54d9ba9f8(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7109d7b54d9ba9f8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7109d7b54d9ba9f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7109D7B54D9BA9F8,
        GROUP_NAME,
        "count_rust_s_d_s_s_7109d7b54d9ba9f8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7109d7b54d9ba9f8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7109d7b54d9ba9f8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7109d7b54d9ba9f8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7109d7b54d9ba9f8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7109d7b54d9ba9f8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7109d7b54d9ba9f8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7109d7b54d9ba9f8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7109d7b54d9ba9f8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7109d7b54d9ba9f8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7109d7b54d9ba9f8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7109d7b54d9ba9f8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7109d7b54d9ba9f8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7109d7b54d9ba9f8)]
    fn reference_7109d7b54d9ba9f8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7109d7b54d9ba9f8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b26ab363dd2a296d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B26AB363DD2A296D,
        GROUP_NAME,
        "count_javascript_0_2_a_za_b26ab363dd2a296d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b26ab363dd2a296d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b26ab363dd2a296d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b26ab363dd2a296d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b26ab363dd2a296d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b26ab363dd2a296d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b26ab363dd2a296d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b26ab363dd2a296d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b26ab363dd2a296d)]
    #[bench::space_run(args = (8usize), setup = setup_native_b26ab363dd2a296d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b26ab363dd2a296d)]
    #[bench::alternating(args = (10usize), setup = setup_native_b26ab363dd2a296d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b26ab363dd2a296d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b26ab363dd2a296d)]
    fn native_b26ab363dd2a296d(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b26ab363dd2a296d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b26ab363dd2a296d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B26AB363DD2A296D,
        GROUP_NAME,
        "count_rust_0_2_a_za_b26ab363dd2a296d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b26ab363dd2a296d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b26ab363dd2a296d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b26ab363dd2a296d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b26ab363dd2a296d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b26ab363dd2a296d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b26ab363dd2a296d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b26ab363dd2a296d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b26ab363dd2a296d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b26ab363dd2a296d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b26ab363dd2a296d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b26ab363dd2a296d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b26ab363dd2a296d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b26ab363dd2a296d)]
    fn rust_b26ab363dd2a296d(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b26ab363dd2a296d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b26ab363dd2a296d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B26AB363DD2A296D,
        GROUP_NAME,
        "count_rust_0_2_a_za_b26ab363dd2a296d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b26ab363dd2a296d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b26ab363dd2a296d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b26ab363dd2a296d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b26ab363dd2a296d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b26ab363dd2a296d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b26ab363dd2a296d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b26ab363dd2a296d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b26ab363dd2a296d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b26ab363dd2a296d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b26ab363dd2a296d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b26ab363dd2a296d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b26ab363dd2a296d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b26ab363dd2a296d)]
    fn reference_b26ab363dd2a296d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b26ab363dd2a296d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0a3d4c443a0ff438(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0A3D4C443A0FF438,
        GROUP_NAME,
        "count_javascript_w_a_z_w_0a3d4c443a0ff438"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0a3d4c443a0ff438)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0a3d4c443a0ff438)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0a3d4c443a0ff438)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0a3d4c443a0ff438)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0a3d4c443a0ff438)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0a3d4c443a0ff438)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0a3d4c443a0ff438)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0a3d4c443a0ff438)]
    #[bench::space_run(args = (8usize), setup = setup_native_0a3d4c443a0ff438)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0a3d4c443a0ff438)]
    #[bench::alternating(args = (10usize), setup = setup_native_0a3d4c443a0ff438)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0a3d4c443a0ff438)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0a3d4c443a0ff438)]
    fn native_0a3d4c443a0ff438(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0a3d4c443a0ff438"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0a3d4c443a0ff438(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0A3D4C443A0FF438,
        GROUP_NAME,
        "count_rust_w_a_z_w_0a3d4c443a0ff438"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0a3d4c443a0ff438)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0a3d4c443a0ff438)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0a3d4c443a0ff438)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0a3d4c443a0ff438)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0a3d4c443a0ff438)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0a3d4c443a0ff438)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0a3d4c443a0ff438)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0a3d4c443a0ff438)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0a3d4c443a0ff438)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0a3d4c443a0ff438)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0a3d4c443a0ff438)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0a3d4c443a0ff438)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0a3d4c443a0ff438)]
    fn rust_0a3d4c443a0ff438(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0a3d4c443a0ff438"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0a3d4c443a0ff438(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0A3D4C443A0FF438,
        GROUP_NAME,
        "count_rust_w_a_z_w_0a3d4c443a0ff438"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0a3d4c443a0ff438)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0a3d4c443a0ff438)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0a3d4c443a0ff438)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0a3d4c443a0ff438)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0a3d4c443a0ff438)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0a3d4c443a0ff438)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0a3d4c443a0ff438)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0a3d4c443a0ff438)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0a3d4c443a0ff438)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0a3d4c443a0ff438)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0a3d4c443a0ff438)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0a3d4c443a0ff438)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0a3d4c443a0ff438)]
    fn reference_0a3d4c443a0ff438(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0a3d4c443a0ff438"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f5ea9b120c3d8f4e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F5EA9B120C3D8F4E,
        GROUP_NAME,
        "count_rust_pattern_f5ea9b120c3d8f4e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f5ea9b120c3d8f4e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f5ea9b120c3d8f4e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f5ea9b120c3d8f4e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f5ea9b120c3d8f4e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f5ea9b120c3d8f4e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f5ea9b120c3d8f4e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f5ea9b120c3d8f4e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f5ea9b120c3d8f4e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f5ea9b120c3d8f4e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f5ea9b120c3d8f4e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f5ea9b120c3d8f4e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f5ea9b120c3d8f4e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f5ea9b120c3d8f4e)]
    fn rust_f5ea9b120c3d8f4e(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f5ea9b120c3d8f4e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f5ea9b120c3d8f4e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F5EA9B120C3D8F4E,
        GROUP_NAME,
        "count_rust_pattern_f5ea9b120c3d8f4e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f5ea9b120c3d8f4e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f5ea9b120c3d8f4e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f5ea9b120c3d8f4e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f5ea9b120c3d8f4e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f5ea9b120c3d8f4e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f5ea9b120c3d8f4e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f5ea9b120c3d8f4e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f5ea9b120c3d8f4e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f5ea9b120c3d8f4e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f5ea9b120c3d8f4e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f5ea9b120c3d8f4e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f5ea9b120c3d8f4e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f5ea9b120c3d8f4e)]
    fn reference_f5ea9b120c3d8f4e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f5ea9b120c3d8f4e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_896acf741d555cf7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_896ACF741D555CF7,
        GROUP_NAME,
        "count_rust_w_w_w_w_896acf741d555cf7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_896acf741d555cf7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_896acf741d555cf7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_896acf741d555cf7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_896acf741d555cf7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_896acf741d555cf7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_896acf741d555cf7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_896acf741d555cf7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_896acf741d555cf7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_896acf741d555cf7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_896acf741d555cf7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_896acf741d555cf7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_896acf741d555cf7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_896acf741d555cf7)]
    fn rust_896acf741d555cf7(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_896acf741d555cf7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_896acf741d555cf7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_896ACF741D555CF7,
        GROUP_NAME,
        "count_rust_w_w_w_w_896acf741d555cf7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_896acf741d555cf7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_896acf741d555cf7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_896acf741d555cf7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_896acf741d555cf7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_896acf741d555cf7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_896acf741d555cf7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_896acf741d555cf7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_896acf741d555cf7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_896acf741d555cf7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_896acf741d555cf7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_896acf741d555cf7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_896acf741d555cf7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_896acf741d555cf7)]
    fn reference_896acf741d555cf7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_896acf741d555cf7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e28d34c99a845765(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E28D34C99A845765,
        GROUP_NAME,
        "count_javascript_pattern_e28d34c99a845765"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e28d34c99a845765)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e28d34c99a845765)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e28d34c99a845765)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e28d34c99a845765)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e28d34c99a845765)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e28d34c99a845765)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e28d34c99a845765)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e28d34c99a845765)]
    #[bench::space_run(args = (8usize), setup = setup_native_e28d34c99a845765)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e28d34c99a845765)]
    #[bench::alternating(args = (10usize), setup = setup_native_e28d34c99a845765)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e28d34c99a845765)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e28d34c99a845765)]
    fn native_e28d34c99a845765(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e28d34c99a845765"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e28d34c99a845765(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E28D34C99A845765,
        GROUP_NAME,
        "count_rust_pattern_e28d34c99a845765"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e28d34c99a845765)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e28d34c99a845765)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e28d34c99a845765)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e28d34c99a845765)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e28d34c99a845765)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e28d34c99a845765)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e28d34c99a845765)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e28d34c99a845765)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e28d34c99a845765)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e28d34c99a845765)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e28d34c99a845765)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e28d34c99a845765)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e28d34c99a845765)]
    fn rust_e28d34c99a845765(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e28d34c99a845765"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e28d34c99a845765(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E28D34C99A845765,
        GROUP_NAME,
        "count_rust_pattern_e28d34c99a845765"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e28d34c99a845765)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e28d34c99a845765)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e28d34c99a845765)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e28d34c99a845765)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e28d34c99a845765)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e28d34c99a845765)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e28d34c99a845765)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e28d34c99a845765)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e28d34c99a845765)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e28d34c99a845765)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e28d34c99a845765)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e28d34c99a845765)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e28d34c99a845765)]
    fn reference_e28d34c99a845765(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e28d34c99a845765"
        );
        std::hint::black_box(result)
    }
    fn setup_native_03acaf7991fd41aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_03ACAF7991FD41AA,
        GROUP_NAME,
        "count_javascript_r_n_r_n_03acaf7991fd41aa"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_03acaf7991fd41aa)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_03acaf7991fd41aa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_03acaf7991fd41aa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_03acaf7991fd41aa)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_03acaf7991fd41aa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_03acaf7991fd41aa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_03acaf7991fd41aa)]
    #[bench::zero_run(args = (7usize), setup = setup_native_03acaf7991fd41aa)]
    #[bench::space_run(args = (8usize), setup = setup_native_03acaf7991fd41aa)]
    #[bench::newline_run(args = (9usize), setup = setup_native_03acaf7991fd41aa)]
    #[bench::alternating(args = (10usize), setup = setup_native_03acaf7991fd41aa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_03acaf7991fd41aa)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_03acaf7991fd41aa)]
    fn native_03acaf7991fd41aa(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_03acaf7991fd41aa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_03acaf7991fd41aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_03ACAF7991FD41AA,
        GROUP_NAME,
        "count_rust_r_n_r_n_03acaf7991fd41aa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_03acaf7991fd41aa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_03acaf7991fd41aa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_03acaf7991fd41aa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_03acaf7991fd41aa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_03acaf7991fd41aa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_03acaf7991fd41aa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_03acaf7991fd41aa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_03acaf7991fd41aa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_03acaf7991fd41aa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_03acaf7991fd41aa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_03acaf7991fd41aa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_03acaf7991fd41aa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_03acaf7991fd41aa)]
    fn rust_03acaf7991fd41aa(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_03acaf7991fd41aa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_03acaf7991fd41aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_03ACAF7991FD41AA,
        GROUP_NAME,
        "count_rust_r_n_r_n_03acaf7991fd41aa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_03acaf7991fd41aa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_03acaf7991fd41aa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_03acaf7991fd41aa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_03acaf7991fd41aa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_03acaf7991fd41aa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_03acaf7991fd41aa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_03acaf7991fd41aa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_03acaf7991fd41aa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_03acaf7991fd41aa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_03acaf7991fd41aa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_03acaf7991fd41aa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_03acaf7991fd41aa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_03acaf7991fd41aa)]
    fn reference_03acaf7991fd41aa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_03acaf7991fd41aa"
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
                criterion::BenchmarkId::new(NATIVE_FD5D68BC0928C9E5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fd5d68bc0928c9e5(regime);
                    bencher.iter(|| native_fd5d68bc0928c9e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FD5D68BC0928C9E5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fd5d68bc0928c9e5(regime);
                    bencher.iter(|| rust_fd5d68bc0928c9e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FD5D68BC0928C9E5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fd5d68bc0928c9e5(regime);
                    bencher.iter(|| reference_fd5d68bc0928c9e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_74703C5F9AD79422.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_74703c5f9ad79422(regime);
                    bencher.iter(|| rust_74703c5f9ad79422(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_74703C5F9AD79422.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_74703c5f9ad79422(regime);
                    bencher.iter(|| reference_74703c5f9ad79422(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E3B16B0B900E40E2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e3b16b0b900e40e2(regime);
                    bencher.iter(|| native_e3b16b0b900e40e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E3B16B0B900E40E2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e3b16b0b900e40e2(regime);
                    bencher.iter(|| rust_e3b16b0b900e40e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E3B16B0B900E40E2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e3b16b0b900e40e2(regime);
                    bencher.iter(|| reference_e3b16b0b900e40e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_604662BE08A6C502.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_604662be08a6c502(regime);
                    bencher.iter(|| native_604662be08a6c502(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_604662BE08A6C502.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_604662be08a6c502(regime);
                    bencher.iter(|| rust_604662be08a6c502(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_604662BE08A6C502.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_604662be08a6c502(regime);
                    bencher.iter(|| reference_604662be08a6c502(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EBCB8691D5B24464.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ebcb8691d5b24464(regime);
                    bencher.iter(|| rust_ebcb8691d5b24464(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EBCB8691D5B24464.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ebcb8691d5b24464(regime);
                    bencher.iter(|| reference_ebcb8691d5b24464(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ACC08506531840F4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_acc08506531840f4(regime);
                    bencher.iter(|| rust_acc08506531840f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ACC08506531840F4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_acc08506531840f4(regime);
                    bencher.iter(|| reference_acc08506531840f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F0EDC0689217189F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f0edc0689217189f(regime);
                    bencher.iter(|| rust_f0edc0689217189f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F0EDC0689217189F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f0edc0689217189f(regime);
                    bencher.iter(|| reference_f0edc0689217189f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_835AF8D69ED8F482.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_835af8d69ed8f482(regime);
                    bencher.iter(|| rust_835af8d69ed8f482(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_835AF8D69ED8F482.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_835af8d69ed8f482(regime);
                    bencher.iter(|| reference_835af8d69ed8f482(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F5A0C4D0CAB4B21E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f5a0c4d0cab4b21e(regime);
                    bencher.iter(|| native_f5a0c4d0cab4b21e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F5A0C4D0CAB4B21E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f5a0c4d0cab4b21e(regime);
                    bencher.iter(|| rust_f5a0c4d0cab4b21e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F5A0C4D0CAB4B21E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f5a0c4d0cab4b21e(regime);
                    bencher.iter(|| reference_f5a0c4d0cab4b21e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7DD221FA4FDC5F87.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7dd221fa4fdc5f87(regime);
                    bencher.iter(|| native_7dd221fa4fdc5f87(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7DD221FA4FDC5F87.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7dd221fa4fdc5f87(regime);
                    bencher.iter(|| rust_7dd221fa4fdc5f87(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7DD221FA4FDC5F87.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7dd221fa4fdc5f87(regime);
                    bencher.iter(|| reference_7dd221fa4fdc5f87(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9259A7ECD09454CD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9259a7ecd09454cd(regime);
                    bencher.iter(|| native_9259a7ecd09454cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9259A7ECD09454CD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9259a7ecd09454cd(regime);
                    bencher.iter(|| rust_9259a7ecd09454cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9259A7ECD09454CD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9259a7ecd09454cd(regime);
                    bencher.iter(|| reference_9259a7ecd09454cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BE95DE9B306C3465.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_be95de9b306c3465(regime);
                    bencher.iter(|| rust_be95de9b306c3465(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BE95DE9B306C3465.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_be95de9b306c3465(regime);
                    bencher.iter(|| reference_be95de9b306c3465(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_642CC09EB6DAAAB1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_642cc09eb6daaab1(regime);
                    bencher.iter(|| native_642cc09eb6daaab1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_642CC09EB6DAAAB1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_642cc09eb6daaab1(regime);
                    bencher.iter(|| rust_642cc09eb6daaab1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_642CC09EB6DAAAB1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_642cc09eb6daaab1(regime);
                    bencher.iter(|| reference_642cc09eb6daaab1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8EB18CB85AF2841F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8eb18cb85af2841f(regime);
                    bencher.iter(|| native_8eb18cb85af2841f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8EB18CB85AF2841F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8eb18cb85af2841f(regime);
                    bencher.iter(|| rust_8eb18cb85af2841f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8EB18CB85AF2841F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8eb18cb85af2841f(regime);
                    bencher.iter(|| reference_8eb18cb85af2841f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8674AD3ECBC75EF8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8674ad3ecbc75ef8(regime);
                    bencher.iter(|| native_8674ad3ecbc75ef8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8674AD3ECBC75EF8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8674ad3ecbc75ef8(regime);
                    bencher.iter(|| rust_8674ad3ecbc75ef8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8674AD3ECBC75EF8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8674ad3ecbc75ef8(regime);
                    bencher.iter(|| reference_8674ad3ecbc75ef8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B1F75B6C2887560D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b1f75b6c2887560d(regime);
                    bencher.iter(|| native_b1f75b6c2887560d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B1F75B6C2887560D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b1f75b6c2887560d(regime);
                    bencher.iter(|| rust_b1f75b6c2887560d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B1F75B6C2887560D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b1f75b6c2887560d(regime);
                    bencher.iter(|| reference_b1f75b6c2887560d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_43B4CC046178EF15.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_43b4cc046178ef15(regime);
                    bencher.iter(|| native_43b4cc046178ef15(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_43B4CC046178EF15.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_43b4cc046178ef15(regime);
                    bencher.iter(|| rust_43b4cc046178ef15(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_43B4CC046178EF15.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_43b4cc046178ef15(regime);
                    bencher.iter(|| reference_43b4cc046178ef15(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E91EC7F7A13A9471.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e91ec7f7a13a9471(regime);
                    bencher.iter(|| native_e91ec7f7a13a9471(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E91EC7F7A13A9471.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e91ec7f7a13a9471(regime);
                    bencher.iter(|| rust_e91ec7f7a13a9471(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E91EC7F7A13A9471.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e91ec7f7a13a9471(regime);
                    bencher.iter(|| reference_e91ec7f7a13a9471(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E61D710C29707D6F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e61d710c29707d6f(regime);
                    bencher.iter(|| native_e61d710c29707d6f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E61D710C29707D6F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e61d710c29707d6f(regime);
                    bencher.iter(|| rust_e61d710c29707d6f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E61D710C29707D6F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e61d710c29707d6f(regime);
                    bencher.iter(|| reference_e61d710c29707d6f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8BA0128617E9A81D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8ba0128617e9a81d(regime);
                    bencher.iter(|| rust_8ba0128617e9a81d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8BA0128617E9A81D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8ba0128617e9a81d(regime);
                    bencher.iter(|| reference_8ba0128617e9a81d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_62A2BC050A10C37E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_62a2bc050a10c37e(regime);
                    bencher.iter(|| rust_62a2bc050a10c37e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_62A2BC050A10C37E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_62a2bc050a10c37e(regime);
                    bencher.iter(|| reference_62a2bc050a10c37e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B8EB8F87DC2AD0D3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b8eb8f87dc2ad0d3(regime);
                    bencher.iter(|| native_b8eb8f87dc2ad0d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B8EB8F87DC2AD0D3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b8eb8f87dc2ad0d3(regime);
                    bencher.iter(|| rust_b8eb8f87dc2ad0d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B8EB8F87DC2AD0D3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b8eb8f87dc2ad0d3(regime);
                    bencher.iter(|| reference_b8eb8f87dc2ad0d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_06E606273FCDF102.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_06e606273fcdf102(regime);
                    bencher.iter(|| native_06e606273fcdf102(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_06E606273FCDF102.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_06e606273fcdf102(regime);
                    bencher.iter(|| rust_06e606273fcdf102(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_06E606273FCDF102.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_06e606273fcdf102(regime);
                    bencher.iter(|| reference_06e606273fcdf102(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_30087D0147AA5C57.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_30087d0147aa5c57(regime);
                    bencher.iter(|| native_30087d0147aa5c57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_30087D0147AA5C57.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_30087d0147aa5c57(regime);
                    bencher.iter(|| rust_30087d0147aa5c57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_30087D0147AA5C57.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_30087d0147aa5c57(regime);
                    bencher.iter(|| reference_30087d0147aa5c57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D399F04A6FCAB32A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d399f04a6fcab32a(regime);
                    bencher.iter(|| native_d399f04a6fcab32a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D399F04A6FCAB32A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d399f04a6fcab32a(regime);
                    bencher.iter(|| rust_d399f04a6fcab32a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D399F04A6FCAB32A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d399f04a6fcab32a(regime);
                    bencher.iter(|| reference_d399f04a6fcab32a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7109D7B54D9BA9F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7109d7b54d9ba9f8(regime);
                    bencher.iter(|| native_7109d7b54d9ba9f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7109D7B54D9BA9F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7109d7b54d9ba9f8(regime);
                    bencher.iter(|| rust_7109d7b54d9ba9f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7109D7B54D9BA9F8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7109d7b54d9ba9f8(regime);
                    bencher.iter(|| reference_7109d7b54d9ba9f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B26AB363DD2A296D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b26ab363dd2a296d(regime);
                    bencher.iter(|| native_b26ab363dd2a296d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B26AB363DD2A296D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b26ab363dd2a296d(regime);
                    bencher.iter(|| rust_b26ab363dd2a296d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B26AB363DD2A296D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b26ab363dd2a296d(regime);
                    bencher.iter(|| reference_b26ab363dd2a296d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0A3D4C443A0FF438.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0a3d4c443a0ff438(regime);
                    bencher.iter(|| native_0a3d4c443a0ff438(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0A3D4C443A0FF438.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0a3d4c443a0ff438(regime);
                    bencher.iter(|| rust_0a3d4c443a0ff438(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0A3D4C443A0FF438.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0a3d4c443a0ff438(regime);
                    bencher.iter(|| reference_0a3d4c443a0ff438(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F5EA9B120C3D8F4E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f5ea9b120c3d8f4e(regime);
                    bencher.iter(|| rust_f5ea9b120c3d8f4e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F5EA9B120C3D8F4E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f5ea9b120c3d8f4e(regime);
                    bencher.iter(|| reference_f5ea9b120c3d8f4e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_896ACF741D555CF7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_896acf741d555cf7(regime);
                    bencher.iter(|| rust_896acf741d555cf7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_896ACF741D555CF7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_896acf741d555cf7(regime);
                    bencher.iter(|| reference_896acf741d555cf7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E28D34C99A845765.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e28d34c99a845765(regime);
                    bencher.iter(|| native_e28d34c99a845765(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E28D34C99A845765.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e28d34c99a845765(regime);
                    bencher.iter(|| rust_e28d34c99a845765(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E28D34C99A845765.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e28d34c99a845765(regime);
                    bencher.iter(|| reference_e28d34c99a845765(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_03ACAF7991FD41AA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_03acaf7991fd41aa(regime);
                    bencher.iter(|| native_03acaf7991fd41aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_03ACAF7991FD41AA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_03acaf7991fd41aa(regime);
                    bencher.iter(|| rust_03acaf7991fd41aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_03ACAF7991FD41AA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_03acaf7991fd41aa(regime);
                    bencher.iter(|| reference_03acaf7991fd41aa(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_FD5D68BC0928C9E5 , RUST_FD5D68BC0928C9E5 , REFERENCE_FD5D68BC0928C9E5 , RUST_74703C5F9AD79422 , REFERENCE_74703C5F9AD79422 , NATIVE_E3B16B0B900E40E2 , RUST_E3B16B0B900E40E2 , REFERENCE_E3B16B0B900E40E2 , NATIVE_604662BE08A6C502 , RUST_604662BE08A6C502 , REFERENCE_604662BE08A6C502 , RUST_EBCB8691D5B24464 , REFERENCE_EBCB8691D5B24464 , RUST_ACC08506531840F4 , REFERENCE_ACC08506531840F4 , RUST_F0EDC0689217189F , REFERENCE_F0EDC0689217189F , RUST_835AF8D69ED8F482 , REFERENCE_835AF8D69ED8F482 , NATIVE_F5A0C4D0CAB4B21E , RUST_F5A0C4D0CAB4B21E , REFERENCE_F5A0C4D0CAB4B21E , NATIVE_7DD221FA4FDC5F87 , RUST_7DD221FA4FDC5F87 , REFERENCE_7DD221FA4FDC5F87 , NATIVE_9259A7ECD09454CD , RUST_9259A7ECD09454CD , REFERENCE_9259A7ECD09454CD , RUST_BE95DE9B306C3465 , REFERENCE_BE95DE9B306C3465 , NATIVE_642CC09EB6DAAAB1 , RUST_642CC09EB6DAAAB1 , REFERENCE_642CC09EB6DAAAB1 , NATIVE_8EB18CB85AF2841F , RUST_8EB18CB85AF2841F , REFERENCE_8EB18CB85AF2841F , NATIVE_8674AD3ECBC75EF8 , RUST_8674AD3ECBC75EF8 , REFERENCE_8674AD3ECBC75EF8 , NATIVE_B1F75B6C2887560D , RUST_B1F75B6C2887560D , REFERENCE_B1F75B6C2887560D , NATIVE_43B4CC046178EF15 , RUST_43B4CC046178EF15 , REFERENCE_43B4CC046178EF15 , NATIVE_E91EC7F7A13A9471 , RUST_E91EC7F7A13A9471 , REFERENCE_E91EC7F7A13A9471 , NATIVE_E61D710C29707D6F , RUST_E61D710C29707D6F , REFERENCE_E61D710C29707D6F , RUST_8BA0128617E9A81D , REFERENCE_8BA0128617E9A81D , RUST_62A2BC050A10C37E , REFERENCE_62A2BC050A10C37E , NATIVE_B8EB8F87DC2AD0D3 , RUST_B8EB8F87DC2AD0D3 , REFERENCE_B8EB8F87DC2AD0D3 , NATIVE_06E606273FCDF102 , RUST_06E606273FCDF102 , REFERENCE_06E606273FCDF102 , NATIVE_30087D0147AA5C57 , RUST_30087D0147AA5C57 , REFERENCE_30087D0147AA5C57 , NATIVE_D399F04A6FCAB32A , RUST_D399F04A6FCAB32A , REFERENCE_D399F04A6FCAB32A , NATIVE_7109D7B54D9BA9F8 , RUST_7109D7B54D9BA9F8 , REFERENCE_7109D7B54D9BA9F8 , NATIVE_B26AB363DD2A296D , RUST_B26AB363DD2A296D , REFERENCE_B26AB363DD2A296D , NATIVE_0A3D4C443A0FF438 , RUST_0A3D4C443A0FF438 , REFERENCE_0A3D4C443A0FF438 , RUST_F5EA9B120C3D8F4E , REFERENCE_F5EA9B120C3D8F4E , RUST_896ACF741D555CF7 , REFERENCE_896ACF741D555CF7 , NATIVE_E28D34C99A845765 , RUST_E28D34C99A845765 , REFERENCE_E28D34C99A845765 , NATIVE_03ACAF7991FD41AA , RUST_03ACAF7991FD41AA , REFERENCE_03ACAF7991FD41AA] , } , } ,);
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
