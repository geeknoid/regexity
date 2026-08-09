//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_repeat_unicode_anchored_012";
regexity::regex!(Native0, "\\b\\d+\\.\\d{2,}\\b", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "\\b\\d+\\.\\d{2,}\\b", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "\\bpostcssrc\\.(\\w+)", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "\\bpostcssrc\\.(\\w+)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "\\blanguage-(\\S+)\\b", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "\\blanguage-(\\S+)\\b", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "\\bfrom\\s+['\"][^'\"]+\\.astro['\"]",
    dialect = JavaScript
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "\\bfrom\\s+['\"][^'\"]+\\.astro['\"]",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "\\bt=\\d{13}&?\\b", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "\\bt=\\d{13}&?\\b", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "\\bObject\\.keys\\(\\s*$", dialect = JavaScript);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "\\bObject\\.keys\\(\\s*$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "\\bObject\\.values\\(\\s*$", dialect = JavaScript);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "\\bObject\\.values\\(\\s*$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "\\bimport\\s*[(/]", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "\\bimport\\s*[(/]", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "\\bvalid\\s*:", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "\\bvalid\\s*:", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "\\binvalid\\s*:", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "\\binvalid\\s*:", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "\\bCURRENT_MODULE\\s*=\\s*[\"'`](webpack\\/lib\\/[^\"'`]+)[\"'`]",
    dialect = JavaScript
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "\\bCURRENT_MODULE\\s*=\\s*[\"'`](webpack\\/lib\\/[^\"'`]+)[\"'`]",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "\\bMSIE\\s(\\d+)", dialect = JavaScript);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "\\bMSIE\\s(\\d+)", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "[?&](v=[\\w.-]+)\\b", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "[?&](v=[\\w.-]+)\\b", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "[/\\\\][^/\\\\]*$", dialect = JavaScript);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "[/\\\\][^/\\\\]*$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "[?#].*$", dialect = JavaScript);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "[?#].*$", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "[#?].*\\.svg$", dialect = JavaScript);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "[#?].*\\.svg$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "[?&]index=\\d+\\.css$", dialect = JavaScript);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "[?&]index=\\d+\\.css$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "\\D+$", dialect = JavaScript);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "\\D+$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "\\s+$", dialect = JavaScript);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "\\s+$", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "[^.]+$", dialect = JavaScript);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "[^.]+$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "[^\\s]+\\s+(\\d+).*$", dialect = JavaScript);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "[^\\s]+\\s+(\\d+).*$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "\\s+\\)$", dialect = JavaScript);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "\\s+\\)$", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "\\s*$", dialect = JavaScript);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "\\s*$", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "\\w*$", dialect = JavaScript);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "\\w*$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "\\d*\\.?\\d+ m?s\\b", dialect = JavaScript);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "\\d*\\.?\\d+ m?s\\b", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, ".*\\.astro$", dialect = JavaScript);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, ".*\\.astro$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "\\s*!important$", dialect = JavaScript);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "\\s*!important$", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "\\s*\\*\\/$", dialect = JavaScript);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "\\s*\\*\\/$", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "[^/]*\\/$", dialect = JavaScript);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "[^/]*\\/$", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "\\s*#\\d+\\s*$", dialect = JavaScript);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "\\s*#\\d+\\s*$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "\\s*\\(#\\d+\\)\\s*$", dialect = JavaScript);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "\\s*\\(#\\d+\\)\\s*$", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "\\s*\\(\\d*\\.?\\d+ m?s\\b\\)$",
    dialect = JavaScript
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "\\s*\\(\\d*\\.?\\d+ m?s\\b\\)$", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 7850usize,
        id: "ee064f8f3461495e",
        pattern: "\\b\\d+\\.\\d{2,}\\b",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/ariaSnapshotRenderer.ts",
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
        index: 7952usize,
        id: "1aa181d91be6a0fe",
        pattern: "\\bpostcssrc\\.(\\w+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/rolldown.dts.config.ts",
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
        index: 7930usize,
        id: "182db77c5116d69f",
        pattern: "\\blanguage-(\\S+)\\b",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/markdown/remark/src/highlight.ts",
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
        index: 7914usize,
        id: "81692fef836cde8a",
        pattern: "\\bfrom\\s+['\"][^'\"]+\\.astro['\"]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/language-tools/language-server/src/plugins/typescript/utils.ts",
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
        index: 7990usize,
        id: "e3aaccd216985d5d",
        pattern: "\\bt=\\d{13}&?\\b",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/utils.ts",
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
        index: 7792usize,
        id: "91475ae8b1983999",
        pattern: "\\bObject\\.keys\\(\\s*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/importMetaGlob.ts",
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
        index: 7793usize,
        id: "b8b788a903c35a5b",
        pattern: "\\bObject\\.values\\(\\s*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/importMetaGlob.ts",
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
        index: 7921usize,
        id: "0c7cf2fcd3107110",
        pattern: "\\bimport\\s*[(/]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/dynamicImportVars.ts",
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
        index: 8004usize,
        id: "54a982d4ac984e4a",
        pattern: "\\bvalid\\s*:",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rule-tester/rule-tester.js",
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
        index: 7922usize,
        id: "c4fd12806d309653",
        pattern: "\\binvalid\\s*:",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rule-tester/rule-tester.js",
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
        index: 7765usize,
        id: "51256a3ae72ed159",
        pattern: "\\bCURRENT_MODULE\\s*=\\s*[\"'`](webpack\\/lib\\/[^\"'`]+)[\"'`]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/tooling/generate-internal-serializables.js",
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
        index: 7788usize,
        id: "ca32b86630561de4",
        pattern: "\\bMSIE\\s(\\d+)",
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
        index: 5556usize,
        id: "e0b3f384e4333045",
        pattern: "[?&](v=[\\w.-]+)\\b",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/constants.ts",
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
        index: 5477usize,
        id: "5d77533a13973a25",
        pattern: "[/\\\\][^/\\\\]*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/rollup/rollup/blob/34b8b924c815ec9413d7821f6fd54cc615584a51/browser/src/path.ts",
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
        index: 5551usize,
        id: "d0ac92e4b2c50531",
        pattern: "[?#].*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/client/client.ts",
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
        index: 5345usize,
        id: "1bc66775c0d076f7",
        pattern: "[#?].*\\.svg$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-vite/src/index.ts",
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
        index: 5561usize,
        id: "cff5739c47abf9b9",
        pattern: "[?&]index=\\d+\\.css$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-vite/src/index.ts",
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
        index: 7278usize,
        id: "17e5ef3d349ece22",
        pattern: "\\D+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/devtools/background.js",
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
        index: 8293usize,
        id: "65e24e3d60ccf537",
        pattern: "\\s+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/max-len.js",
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
        index: 5889usize,
        id: "e7a3e95e0716972e",
        pattern: "[^.]+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/lodash/lodash/blob/a666ba591064c8011988275790ad7d625279f09c/lodash.js",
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
        index: 6003usize,
        id: "6f16f1ed2bbd5c41",
        pattern: "[^\\s]+\\s+(\\d+).*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright-core/src/server/android/android.ts",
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
        index: 8318usize,
        id: "27a4e642787aeee2",
        pattern: "\\s+\\)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-css/printer-postcss.js",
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
        index: 8168usize,
        id: "65dee03d60ca0476",
        pattern: "\\s*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/indent.js",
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
        index: 8382usize,
        id: "8994743d75509cca",
        pattern: "\\w*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/lodash/lodash/blob/a666ba591064c8011988275790ad7d625279f09c/lodash.js",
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
        index: 8010usize,
        id: "af526d739ad6892e",
        pattern: "\\d*\\.?\\d+ m?s\\b",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/e2e/Utils.ts",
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
        index: 3493usize,
        id: "2e927e72be6ac41a",
        pattern: ".*\\.astro$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/integrations/markdoc/src/load-config.ts",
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
        index: 8162usize,
        id: "4c71db48bc06a943",
        pattern: "\\s*!important$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/packages/runtime-dom/src/modules/style.ts",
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
        index: 8262usize,
        id: "a5d15d7695315ffb",
        pattern: "\\s*\\*\\/$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/migrate/index.js",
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
        index: 5898usize,
        id: "b0f66b448160b3e1",
        pattern: "[^/]*\\/$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/releasing/commands/src/publish/registryConfigKeys.ts",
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
        index: 8167usize,
        id: "457f8061c67bbe9f",
        pattern: "\\s*#\\d+\\s*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/utils/changelog.js",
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
        index: 8249usize,
        id: "6bc43ad48ef51bc0",
        pattern: "\\s*\\(#\\d+\\)\\s*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/utils/changelog.js",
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
        index: 8253usize,
        id: "5b9bc6ba73a0429c",
        pattern: "\\s*\\(\\d*\\.?\\d+ m?s\\b\\)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/e2e/Utils.ts",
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
    fn setup_native_ee064f8f3461495e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EE064F8F3461495E,
        GROUP_NAME,
        "count_javascript_b_d_d_2_ee064f8f3461495e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ee064f8f3461495e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ee064f8f3461495e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ee064f8f3461495e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ee064f8f3461495e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ee064f8f3461495e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ee064f8f3461495e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ee064f8f3461495e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ee064f8f3461495e)]
    #[bench::space_run(args = (8usize), setup = setup_native_ee064f8f3461495e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ee064f8f3461495e)]
    #[bench::alternating(args = (10usize), setup = setup_native_ee064f8f3461495e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ee064f8f3461495e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ee064f8f3461495e)]
    fn native_ee064f8f3461495e(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ee064f8f3461495e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ee064f8f3461495e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EE064F8F3461495E,
        GROUP_NAME,
        "count_rust_b_d_d_2_ee064f8f3461495e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ee064f8f3461495e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ee064f8f3461495e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ee064f8f3461495e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ee064f8f3461495e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ee064f8f3461495e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ee064f8f3461495e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ee064f8f3461495e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ee064f8f3461495e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ee064f8f3461495e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ee064f8f3461495e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ee064f8f3461495e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ee064f8f3461495e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ee064f8f3461495e)]
    fn rust_ee064f8f3461495e(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ee064f8f3461495e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ee064f8f3461495e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EE064F8F3461495E,
        GROUP_NAME,
        "count_rust_b_d_d_2_ee064f8f3461495e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ee064f8f3461495e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ee064f8f3461495e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ee064f8f3461495e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ee064f8f3461495e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ee064f8f3461495e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ee064f8f3461495e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ee064f8f3461495e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ee064f8f3461495e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ee064f8f3461495e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ee064f8f3461495e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ee064f8f3461495e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ee064f8f3461495e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ee064f8f3461495e)]
    fn reference_ee064f8f3461495e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ee064f8f3461495e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1aa181d91be6a0fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1AA181D91BE6A0FE,
        GROUP_NAME,
        "count_javascript_bpostcssrc_w_1aa181d91be6a0fe"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1aa181d91be6a0fe)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1aa181d91be6a0fe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1aa181d91be6a0fe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1aa181d91be6a0fe)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1aa181d91be6a0fe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1aa181d91be6a0fe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1aa181d91be6a0fe)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1aa181d91be6a0fe)]
    #[bench::space_run(args = (8usize), setup = setup_native_1aa181d91be6a0fe)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1aa181d91be6a0fe)]
    #[bench::alternating(args = (10usize), setup = setup_native_1aa181d91be6a0fe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1aa181d91be6a0fe)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1aa181d91be6a0fe)]
    fn native_1aa181d91be6a0fe(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1aa181d91be6a0fe"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1aa181d91be6a0fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1AA181D91BE6A0FE,
        GROUP_NAME,
        "count_rust_bpostcssrc_w_1aa181d91be6a0fe"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1aa181d91be6a0fe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1aa181d91be6a0fe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1aa181d91be6a0fe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1aa181d91be6a0fe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1aa181d91be6a0fe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1aa181d91be6a0fe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1aa181d91be6a0fe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1aa181d91be6a0fe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1aa181d91be6a0fe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1aa181d91be6a0fe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1aa181d91be6a0fe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1aa181d91be6a0fe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1aa181d91be6a0fe)]
    fn rust_1aa181d91be6a0fe(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1aa181d91be6a0fe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1aa181d91be6a0fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1AA181D91BE6A0FE,
        GROUP_NAME,
        "count_rust_bpostcssrc_w_1aa181d91be6a0fe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1aa181d91be6a0fe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1aa181d91be6a0fe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1aa181d91be6a0fe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1aa181d91be6a0fe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1aa181d91be6a0fe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1aa181d91be6a0fe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1aa181d91be6a0fe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1aa181d91be6a0fe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1aa181d91be6a0fe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1aa181d91be6a0fe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1aa181d91be6a0fe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1aa181d91be6a0fe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1aa181d91be6a0fe)]
    fn reference_1aa181d91be6a0fe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1aa181d91be6a0fe"
        );
        std::hint::black_box(result)
    }
    fn setup_native_182db77c5116d69f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_182DB77C5116D69F,
        GROUP_NAME,
        "count_javascript_blanguage_s_b_182db77c5116d69f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_182db77c5116d69f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_182db77c5116d69f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_182db77c5116d69f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_182db77c5116d69f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_182db77c5116d69f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_182db77c5116d69f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_182db77c5116d69f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_182db77c5116d69f)]
    #[bench::space_run(args = (8usize), setup = setup_native_182db77c5116d69f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_182db77c5116d69f)]
    #[bench::alternating(args = (10usize), setup = setup_native_182db77c5116d69f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_182db77c5116d69f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_182db77c5116d69f)]
    fn native_182db77c5116d69f(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_182db77c5116d69f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_182db77c5116d69f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_182DB77C5116D69F,
        GROUP_NAME,
        "count_rust_blanguage_s_b_182db77c5116d69f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_182db77c5116d69f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_182db77c5116d69f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_182db77c5116d69f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_182db77c5116d69f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_182db77c5116d69f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_182db77c5116d69f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_182db77c5116d69f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_182db77c5116d69f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_182db77c5116d69f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_182db77c5116d69f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_182db77c5116d69f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_182db77c5116d69f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_182db77c5116d69f)]
    fn rust_182db77c5116d69f(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_182db77c5116d69f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_182db77c5116d69f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_182DB77C5116D69F,
        GROUP_NAME,
        "count_rust_blanguage_s_b_182db77c5116d69f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_182db77c5116d69f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_182db77c5116d69f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_182db77c5116d69f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_182db77c5116d69f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_182db77c5116d69f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_182db77c5116d69f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_182db77c5116d69f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_182db77c5116d69f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_182db77c5116d69f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_182db77c5116d69f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_182db77c5116d69f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_182db77c5116d69f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_182db77c5116d69f)]
    fn reference_182db77c5116d69f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_182db77c5116d69f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_81692fef836cde8a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_81692FEF836CDE8A,
        GROUP_NAME,
        "count_javascript_bfrom_s_astro_81692fef836cde8a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_81692fef836cde8a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_81692fef836cde8a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_81692fef836cde8a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_81692fef836cde8a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_81692fef836cde8a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_81692fef836cde8a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_81692fef836cde8a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_81692fef836cde8a)]
    #[bench::space_run(args = (8usize), setup = setup_native_81692fef836cde8a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_81692fef836cde8a)]
    #[bench::alternating(args = (10usize), setup = setup_native_81692fef836cde8a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_81692fef836cde8a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_81692fef836cde8a)]
    fn native_81692fef836cde8a(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_81692fef836cde8a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_81692fef836cde8a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_81692FEF836CDE8A,
        GROUP_NAME,
        "count_rust_bfrom_s_astro_81692fef836cde8a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_81692fef836cde8a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_81692fef836cde8a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_81692fef836cde8a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_81692fef836cde8a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_81692fef836cde8a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_81692fef836cde8a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_81692fef836cde8a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_81692fef836cde8a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_81692fef836cde8a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_81692fef836cde8a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_81692fef836cde8a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_81692fef836cde8a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_81692fef836cde8a)]
    fn rust_81692fef836cde8a(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_81692fef836cde8a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_81692fef836cde8a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_81692FEF836CDE8A,
        GROUP_NAME,
        "count_rust_bfrom_s_astro_81692fef836cde8a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_81692fef836cde8a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_81692fef836cde8a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_81692fef836cde8a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_81692fef836cde8a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_81692fef836cde8a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_81692fef836cde8a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_81692fef836cde8a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_81692fef836cde8a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_81692fef836cde8a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_81692fef836cde8a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_81692fef836cde8a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_81692fef836cde8a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_81692fef836cde8a)]
    fn reference_81692fef836cde8a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_81692fef836cde8a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e3aaccd216985d5d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E3AACCD216985D5D,
        GROUP_NAME,
        "count_javascript_bt_d_13_b_e3aaccd216985d5d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e3aaccd216985d5d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e3aaccd216985d5d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e3aaccd216985d5d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e3aaccd216985d5d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e3aaccd216985d5d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e3aaccd216985d5d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e3aaccd216985d5d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e3aaccd216985d5d)]
    #[bench::space_run(args = (8usize), setup = setup_native_e3aaccd216985d5d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e3aaccd216985d5d)]
    #[bench::alternating(args = (10usize), setup = setup_native_e3aaccd216985d5d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e3aaccd216985d5d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e3aaccd216985d5d)]
    fn native_e3aaccd216985d5d(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e3aaccd216985d5d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e3aaccd216985d5d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E3AACCD216985D5D,
        GROUP_NAME,
        "count_rust_bt_d_13_b_e3aaccd216985d5d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e3aaccd216985d5d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e3aaccd216985d5d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e3aaccd216985d5d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e3aaccd216985d5d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e3aaccd216985d5d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e3aaccd216985d5d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e3aaccd216985d5d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e3aaccd216985d5d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e3aaccd216985d5d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e3aaccd216985d5d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e3aaccd216985d5d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e3aaccd216985d5d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e3aaccd216985d5d)]
    fn rust_e3aaccd216985d5d(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e3aaccd216985d5d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e3aaccd216985d5d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E3AACCD216985D5D,
        GROUP_NAME,
        "count_rust_bt_d_13_b_e3aaccd216985d5d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e3aaccd216985d5d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e3aaccd216985d5d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e3aaccd216985d5d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e3aaccd216985d5d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e3aaccd216985d5d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e3aaccd216985d5d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e3aaccd216985d5d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e3aaccd216985d5d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e3aaccd216985d5d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e3aaccd216985d5d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e3aaccd216985d5d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e3aaccd216985d5d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e3aaccd216985d5d)]
    fn reference_e3aaccd216985d5d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e3aaccd216985d5d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_91475ae8b1983999(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_91475AE8B1983999,
        GROUP_NAME,
        "count_javascript_bobject_keys_s_91475ae8b1983999"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_91475ae8b1983999)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_91475ae8b1983999)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_91475ae8b1983999)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_91475ae8b1983999)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_91475ae8b1983999)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_91475ae8b1983999)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_91475ae8b1983999)]
    #[bench::zero_run(args = (7usize), setup = setup_native_91475ae8b1983999)]
    #[bench::space_run(args = (8usize), setup = setup_native_91475ae8b1983999)]
    #[bench::newline_run(args = (9usize), setup = setup_native_91475ae8b1983999)]
    #[bench::alternating(args = (10usize), setup = setup_native_91475ae8b1983999)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_91475ae8b1983999)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_91475ae8b1983999)]
    fn native_91475ae8b1983999(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_91475ae8b1983999"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_91475ae8b1983999(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_91475AE8B1983999,
        GROUP_NAME,
        "count_rust_bobject_keys_s_91475ae8b1983999"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_91475ae8b1983999)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_91475ae8b1983999)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_91475ae8b1983999)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_91475ae8b1983999)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_91475ae8b1983999)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_91475ae8b1983999)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_91475ae8b1983999)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_91475ae8b1983999)]
    #[bench::space_run(args = (8usize), setup = setup_rust_91475ae8b1983999)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_91475ae8b1983999)]
    #[bench::alternating(args = (10usize), setup = setup_rust_91475ae8b1983999)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_91475ae8b1983999)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_91475ae8b1983999)]
    fn rust_91475ae8b1983999(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_91475ae8b1983999"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_91475ae8b1983999(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_91475AE8B1983999,
        GROUP_NAME,
        "count_rust_bobject_keys_s_91475ae8b1983999"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_91475ae8b1983999)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_91475ae8b1983999)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_91475ae8b1983999)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_91475ae8b1983999)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_91475ae8b1983999)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_91475ae8b1983999)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_91475ae8b1983999)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_91475ae8b1983999)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_91475ae8b1983999)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_91475ae8b1983999)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_91475ae8b1983999)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_91475ae8b1983999)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_91475ae8b1983999)]
    fn reference_91475ae8b1983999(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_91475ae8b1983999"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b8b788a903c35a5b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B8B788A903C35A5B,
        GROUP_NAME,
        "count_javascript_bobject_values_s_b8b788a903c35a5b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b8b788a903c35a5b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b8b788a903c35a5b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b8b788a903c35a5b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b8b788a903c35a5b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b8b788a903c35a5b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b8b788a903c35a5b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b8b788a903c35a5b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b8b788a903c35a5b)]
    #[bench::space_run(args = (8usize), setup = setup_native_b8b788a903c35a5b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b8b788a903c35a5b)]
    #[bench::alternating(args = (10usize), setup = setup_native_b8b788a903c35a5b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b8b788a903c35a5b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b8b788a903c35a5b)]
    fn native_b8b788a903c35a5b(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b8b788a903c35a5b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b8b788a903c35a5b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B8B788A903C35A5B,
        GROUP_NAME,
        "count_rust_bobject_values_s_b8b788a903c35a5b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b8b788a903c35a5b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b8b788a903c35a5b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b8b788a903c35a5b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b8b788a903c35a5b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b8b788a903c35a5b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b8b788a903c35a5b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b8b788a903c35a5b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b8b788a903c35a5b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b8b788a903c35a5b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b8b788a903c35a5b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b8b788a903c35a5b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b8b788a903c35a5b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b8b788a903c35a5b)]
    fn rust_b8b788a903c35a5b(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b8b788a903c35a5b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b8b788a903c35a5b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B8B788A903C35A5B,
        GROUP_NAME,
        "count_rust_bobject_values_s_b8b788a903c35a5b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b8b788a903c35a5b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b8b788a903c35a5b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b8b788a903c35a5b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b8b788a903c35a5b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b8b788a903c35a5b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b8b788a903c35a5b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b8b788a903c35a5b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b8b788a903c35a5b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b8b788a903c35a5b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b8b788a903c35a5b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b8b788a903c35a5b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b8b788a903c35a5b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b8b788a903c35a5b)]
    fn reference_b8b788a903c35a5b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b8b788a903c35a5b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0c7cf2fcd3107110(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0C7CF2FCD3107110,
        GROUP_NAME,
        "count_javascript_bimport_s_0c7cf2fcd3107110"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0c7cf2fcd3107110)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0c7cf2fcd3107110)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0c7cf2fcd3107110)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0c7cf2fcd3107110)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0c7cf2fcd3107110)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0c7cf2fcd3107110)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0c7cf2fcd3107110)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0c7cf2fcd3107110)]
    #[bench::space_run(args = (8usize), setup = setup_native_0c7cf2fcd3107110)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0c7cf2fcd3107110)]
    #[bench::alternating(args = (10usize), setup = setup_native_0c7cf2fcd3107110)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0c7cf2fcd3107110)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0c7cf2fcd3107110)]
    fn native_0c7cf2fcd3107110(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0c7cf2fcd3107110"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0c7cf2fcd3107110(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0C7CF2FCD3107110,
        GROUP_NAME,
        "count_rust_bimport_s_0c7cf2fcd3107110"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0c7cf2fcd3107110)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0c7cf2fcd3107110)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0c7cf2fcd3107110)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0c7cf2fcd3107110)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0c7cf2fcd3107110)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0c7cf2fcd3107110)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0c7cf2fcd3107110)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0c7cf2fcd3107110)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0c7cf2fcd3107110)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0c7cf2fcd3107110)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0c7cf2fcd3107110)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0c7cf2fcd3107110)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0c7cf2fcd3107110)]
    fn rust_0c7cf2fcd3107110(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0c7cf2fcd3107110"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0c7cf2fcd3107110(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0C7CF2FCD3107110,
        GROUP_NAME,
        "count_rust_bimport_s_0c7cf2fcd3107110"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0c7cf2fcd3107110)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0c7cf2fcd3107110)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0c7cf2fcd3107110)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0c7cf2fcd3107110)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0c7cf2fcd3107110)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0c7cf2fcd3107110)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0c7cf2fcd3107110)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0c7cf2fcd3107110)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0c7cf2fcd3107110)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0c7cf2fcd3107110)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0c7cf2fcd3107110)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0c7cf2fcd3107110)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0c7cf2fcd3107110)]
    fn reference_0c7cf2fcd3107110(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0c7cf2fcd3107110"
        );
        std::hint::black_box(result)
    }
    fn setup_native_54a982d4ac984e4a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_54A982D4AC984E4A,
        GROUP_NAME,
        "count_javascript_bvalid_s_54a982d4ac984e4a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_54a982d4ac984e4a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_54a982d4ac984e4a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_54a982d4ac984e4a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_54a982d4ac984e4a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_54a982d4ac984e4a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_54a982d4ac984e4a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_54a982d4ac984e4a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_54a982d4ac984e4a)]
    #[bench::space_run(args = (8usize), setup = setup_native_54a982d4ac984e4a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_54a982d4ac984e4a)]
    #[bench::alternating(args = (10usize), setup = setup_native_54a982d4ac984e4a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_54a982d4ac984e4a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_54a982d4ac984e4a)]
    fn native_54a982d4ac984e4a(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_54a982d4ac984e4a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_54a982d4ac984e4a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_54A982D4AC984E4A,
        GROUP_NAME,
        "count_rust_bvalid_s_54a982d4ac984e4a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_54a982d4ac984e4a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_54a982d4ac984e4a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_54a982d4ac984e4a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_54a982d4ac984e4a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_54a982d4ac984e4a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_54a982d4ac984e4a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_54a982d4ac984e4a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_54a982d4ac984e4a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_54a982d4ac984e4a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_54a982d4ac984e4a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_54a982d4ac984e4a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_54a982d4ac984e4a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_54a982d4ac984e4a)]
    fn rust_54a982d4ac984e4a(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_54a982d4ac984e4a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_54a982d4ac984e4a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_54A982D4AC984E4A,
        GROUP_NAME,
        "count_rust_bvalid_s_54a982d4ac984e4a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_54a982d4ac984e4a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_54a982d4ac984e4a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_54a982d4ac984e4a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_54a982d4ac984e4a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_54a982d4ac984e4a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_54a982d4ac984e4a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_54a982d4ac984e4a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_54a982d4ac984e4a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_54a982d4ac984e4a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_54a982d4ac984e4a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_54a982d4ac984e4a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_54a982d4ac984e4a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_54a982d4ac984e4a)]
    fn reference_54a982d4ac984e4a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_54a982d4ac984e4a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c4fd12806d309653(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C4FD12806D309653,
        GROUP_NAME,
        "count_javascript_binvalid_s_c4fd12806d309653"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c4fd12806d309653)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c4fd12806d309653)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c4fd12806d309653)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c4fd12806d309653)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c4fd12806d309653)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c4fd12806d309653)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c4fd12806d309653)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c4fd12806d309653)]
    #[bench::space_run(args = (8usize), setup = setup_native_c4fd12806d309653)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c4fd12806d309653)]
    #[bench::alternating(args = (10usize), setup = setup_native_c4fd12806d309653)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c4fd12806d309653)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c4fd12806d309653)]
    fn native_c4fd12806d309653(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c4fd12806d309653"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c4fd12806d309653(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C4FD12806D309653,
        GROUP_NAME,
        "count_rust_binvalid_s_c4fd12806d309653"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c4fd12806d309653)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c4fd12806d309653)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c4fd12806d309653)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c4fd12806d309653)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c4fd12806d309653)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c4fd12806d309653)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c4fd12806d309653)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c4fd12806d309653)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c4fd12806d309653)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c4fd12806d309653)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c4fd12806d309653)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c4fd12806d309653)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c4fd12806d309653)]
    fn rust_c4fd12806d309653(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c4fd12806d309653"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c4fd12806d309653(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C4FD12806D309653,
        GROUP_NAME,
        "count_rust_binvalid_s_c4fd12806d309653"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c4fd12806d309653)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c4fd12806d309653)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c4fd12806d309653)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c4fd12806d309653)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c4fd12806d309653)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c4fd12806d309653)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c4fd12806d309653)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c4fd12806d309653)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c4fd12806d309653)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c4fd12806d309653)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c4fd12806d309653)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c4fd12806d309653)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c4fd12806d309653)]
    fn reference_c4fd12806d309653(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c4fd12806d309653"
        );
        std::hint::black_box(result)
    }
    fn setup_native_51256a3ae72ed159(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_51256A3AE72ED159,
        GROUP_NAME,
        "count_javascript_bcurrent_module_s_s_51256a3ae72ed159"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_51256a3ae72ed159)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_51256a3ae72ed159)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_51256a3ae72ed159)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_51256a3ae72ed159)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_51256a3ae72ed159)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_51256a3ae72ed159)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_51256a3ae72ed159)]
    #[bench::zero_run(args = (7usize), setup = setup_native_51256a3ae72ed159)]
    #[bench::space_run(args = (8usize), setup = setup_native_51256a3ae72ed159)]
    #[bench::newline_run(args = (9usize), setup = setup_native_51256a3ae72ed159)]
    #[bench::alternating(args = (10usize), setup = setup_native_51256a3ae72ed159)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_51256a3ae72ed159)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_51256a3ae72ed159)]
    fn native_51256a3ae72ed159(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_51256a3ae72ed159"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_51256a3ae72ed159(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_51256A3AE72ED159,
        GROUP_NAME,
        "count_rust_bcurrent_module_s_s_51256a3ae72ed159"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_51256a3ae72ed159)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_51256a3ae72ed159)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_51256a3ae72ed159)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_51256a3ae72ed159)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_51256a3ae72ed159)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_51256a3ae72ed159)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_51256a3ae72ed159)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_51256a3ae72ed159)]
    #[bench::space_run(args = (8usize), setup = setup_rust_51256a3ae72ed159)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_51256a3ae72ed159)]
    #[bench::alternating(args = (10usize), setup = setup_rust_51256a3ae72ed159)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_51256a3ae72ed159)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_51256a3ae72ed159)]
    fn rust_51256a3ae72ed159(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_51256a3ae72ed159"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_51256a3ae72ed159(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_51256A3AE72ED159,
        GROUP_NAME,
        "count_rust_bcurrent_module_s_s_51256a3ae72ed159"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_51256a3ae72ed159)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_51256a3ae72ed159)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_51256a3ae72ed159)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_51256a3ae72ed159)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_51256a3ae72ed159)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_51256a3ae72ed159)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_51256a3ae72ed159)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_51256a3ae72ed159)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_51256a3ae72ed159)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_51256a3ae72ed159)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_51256a3ae72ed159)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_51256a3ae72ed159)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_51256a3ae72ed159)]
    fn reference_51256a3ae72ed159(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_51256a3ae72ed159"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ca32b86630561de4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CA32B86630561DE4,
        GROUP_NAME,
        "count_javascript_bmsie_s_d_ca32b86630561de4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ca32b86630561de4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ca32b86630561de4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ca32b86630561de4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ca32b86630561de4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ca32b86630561de4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ca32b86630561de4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ca32b86630561de4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ca32b86630561de4)]
    #[bench::space_run(args = (8usize), setup = setup_native_ca32b86630561de4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ca32b86630561de4)]
    #[bench::alternating(args = (10usize), setup = setup_native_ca32b86630561de4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ca32b86630561de4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ca32b86630561de4)]
    fn native_ca32b86630561de4(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ca32b86630561de4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ca32b86630561de4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CA32B86630561DE4,
        GROUP_NAME,
        "count_rust_bmsie_s_d_ca32b86630561de4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ca32b86630561de4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ca32b86630561de4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ca32b86630561de4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ca32b86630561de4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ca32b86630561de4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ca32b86630561de4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ca32b86630561de4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ca32b86630561de4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ca32b86630561de4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ca32b86630561de4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ca32b86630561de4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ca32b86630561de4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ca32b86630561de4)]
    fn rust_ca32b86630561de4(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ca32b86630561de4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ca32b86630561de4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CA32B86630561DE4,
        GROUP_NAME,
        "count_rust_bmsie_s_d_ca32b86630561de4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ca32b86630561de4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ca32b86630561de4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ca32b86630561de4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ca32b86630561de4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ca32b86630561de4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ca32b86630561de4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ca32b86630561de4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ca32b86630561de4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ca32b86630561de4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ca32b86630561de4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ca32b86630561de4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ca32b86630561de4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ca32b86630561de4)]
    fn reference_ca32b86630561de4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ca32b86630561de4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e0b3f384e4333045(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E0B3F384E4333045,
        GROUP_NAME,
        "count_javascript_v_w_b_e0b3f384e4333045"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e0b3f384e4333045)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e0b3f384e4333045)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e0b3f384e4333045)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e0b3f384e4333045)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e0b3f384e4333045)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e0b3f384e4333045)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e0b3f384e4333045)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e0b3f384e4333045)]
    #[bench::space_run(args = (8usize), setup = setup_native_e0b3f384e4333045)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e0b3f384e4333045)]
    #[bench::alternating(args = (10usize), setup = setup_native_e0b3f384e4333045)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e0b3f384e4333045)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e0b3f384e4333045)]
    fn native_e0b3f384e4333045(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e0b3f384e4333045"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e0b3f384e4333045(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E0B3F384E4333045, GROUP_NAME, "count_rust_v_w_b_e0b3f384e4333045")]
    #[bench::empty(args = (0usize), setup = setup_rust_e0b3f384e4333045)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e0b3f384e4333045)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e0b3f384e4333045)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e0b3f384e4333045)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e0b3f384e4333045)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e0b3f384e4333045)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e0b3f384e4333045)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e0b3f384e4333045)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e0b3f384e4333045)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e0b3f384e4333045)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e0b3f384e4333045)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e0b3f384e4333045)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e0b3f384e4333045)]
    fn rust_e0b3f384e4333045(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e0b3f384e4333045"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e0b3f384e4333045(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E0B3F384E4333045,
        GROUP_NAME,
        "count_rust_v_w_b_e0b3f384e4333045"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e0b3f384e4333045)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e0b3f384e4333045)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e0b3f384e4333045)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e0b3f384e4333045)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e0b3f384e4333045)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e0b3f384e4333045)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e0b3f384e4333045)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e0b3f384e4333045)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e0b3f384e4333045)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e0b3f384e4333045)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e0b3f384e4333045)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e0b3f384e4333045)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e0b3f384e4333045)]
    fn reference_e0b3f384e4333045(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e0b3f384e4333045"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5d77533a13973a25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5D77533A13973A25,
        GROUP_NAME,
        "count_rust_pattern_5d77533a13973a25"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5d77533a13973a25)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5d77533a13973a25)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5d77533a13973a25)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5d77533a13973a25)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5d77533a13973a25)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5d77533a13973a25)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5d77533a13973a25)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5d77533a13973a25)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5d77533a13973a25)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5d77533a13973a25)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5d77533a13973a25)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5d77533a13973a25)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5d77533a13973a25)]
    fn rust_5d77533a13973a25(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5d77533a13973a25"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5d77533a13973a25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5D77533A13973A25,
        GROUP_NAME,
        "count_rust_pattern_5d77533a13973a25"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5d77533a13973a25)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5d77533a13973a25)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5d77533a13973a25)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5d77533a13973a25)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5d77533a13973a25)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5d77533a13973a25)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5d77533a13973a25)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5d77533a13973a25)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5d77533a13973a25)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5d77533a13973a25)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5d77533a13973a25)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5d77533a13973a25)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5d77533a13973a25)]
    fn reference_5d77533a13973a25(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5d77533a13973a25"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d0ac92e4b2c50531(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D0AC92E4B2C50531,
        GROUP_NAME,
        "count_javascript_pattern_d0ac92e4b2c50531"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d0ac92e4b2c50531)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d0ac92e4b2c50531)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d0ac92e4b2c50531)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d0ac92e4b2c50531)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d0ac92e4b2c50531)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d0ac92e4b2c50531)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d0ac92e4b2c50531)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d0ac92e4b2c50531)]
    #[bench::space_run(args = (8usize), setup = setup_native_d0ac92e4b2c50531)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d0ac92e4b2c50531)]
    #[bench::alternating(args = (10usize), setup = setup_native_d0ac92e4b2c50531)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d0ac92e4b2c50531)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d0ac92e4b2c50531)]
    fn native_d0ac92e4b2c50531(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d0ac92e4b2c50531"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d0ac92e4b2c50531(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D0AC92E4B2C50531,
        GROUP_NAME,
        "count_rust_pattern_d0ac92e4b2c50531"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d0ac92e4b2c50531)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d0ac92e4b2c50531)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d0ac92e4b2c50531)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d0ac92e4b2c50531)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d0ac92e4b2c50531)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d0ac92e4b2c50531)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d0ac92e4b2c50531)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d0ac92e4b2c50531)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d0ac92e4b2c50531)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d0ac92e4b2c50531)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d0ac92e4b2c50531)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d0ac92e4b2c50531)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d0ac92e4b2c50531)]
    fn rust_d0ac92e4b2c50531(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d0ac92e4b2c50531"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d0ac92e4b2c50531(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D0AC92E4B2C50531,
        GROUP_NAME,
        "count_rust_pattern_d0ac92e4b2c50531"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d0ac92e4b2c50531)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d0ac92e4b2c50531)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d0ac92e4b2c50531)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d0ac92e4b2c50531)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d0ac92e4b2c50531)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d0ac92e4b2c50531)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d0ac92e4b2c50531)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d0ac92e4b2c50531)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d0ac92e4b2c50531)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d0ac92e4b2c50531)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d0ac92e4b2c50531)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d0ac92e4b2c50531)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d0ac92e4b2c50531)]
    fn reference_d0ac92e4b2c50531(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d0ac92e4b2c50531"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1bc66775c0d076f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1BC66775C0D076F7,
        GROUP_NAME,
        "count_javascript_svg_1bc66775c0d076f7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1bc66775c0d076f7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1bc66775c0d076f7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1bc66775c0d076f7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1bc66775c0d076f7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1bc66775c0d076f7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1bc66775c0d076f7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1bc66775c0d076f7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1bc66775c0d076f7)]
    #[bench::space_run(args = (8usize), setup = setup_native_1bc66775c0d076f7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1bc66775c0d076f7)]
    #[bench::alternating(args = (10usize), setup = setup_native_1bc66775c0d076f7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1bc66775c0d076f7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1bc66775c0d076f7)]
    fn native_1bc66775c0d076f7(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1bc66775c0d076f7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1bc66775c0d076f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1BC66775C0D076F7, GROUP_NAME, "count_rust_svg_1bc66775c0d076f7")]
    #[bench::empty(args = (0usize), setup = setup_rust_1bc66775c0d076f7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1bc66775c0d076f7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1bc66775c0d076f7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1bc66775c0d076f7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1bc66775c0d076f7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1bc66775c0d076f7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1bc66775c0d076f7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1bc66775c0d076f7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1bc66775c0d076f7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1bc66775c0d076f7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1bc66775c0d076f7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1bc66775c0d076f7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1bc66775c0d076f7)]
    fn rust_1bc66775c0d076f7(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1bc66775c0d076f7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1bc66775c0d076f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1BC66775C0D076F7,
        GROUP_NAME,
        "count_rust_svg_1bc66775c0d076f7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1bc66775c0d076f7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1bc66775c0d076f7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1bc66775c0d076f7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1bc66775c0d076f7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1bc66775c0d076f7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1bc66775c0d076f7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1bc66775c0d076f7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1bc66775c0d076f7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1bc66775c0d076f7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1bc66775c0d076f7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1bc66775c0d076f7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1bc66775c0d076f7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1bc66775c0d076f7)]
    fn reference_1bc66775c0d076f7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1bc66775c0d076f7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cff5739c47abf9b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CFF5739C47ABF9B9,
        GROUP_NAME,
        "count_javascript_index_d_css_cff5739c47abf9b9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cff5739c47abf9b9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cff5739c47abf9b9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cff5739c47abf9b9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cff5739c47abf9b9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cff5739c47abf9b9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cff5739c47abf9b9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cff5739c47abf9b9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cff5739c47abf9b9)]
    #[bench::space_run(args = (8usize), setup = setup_native_cff5739c47abf9b9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cff5739c47abf9b9)]
    #[bench::alternating(args = (10usize), setup = setup_native_cff5739c47abf9b9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cff5739c47abf9b9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cff5739c47abf9b9)]
    fn native_cff5739c47abf9b9(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cff5739c47abf9b9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cff5739c47abf9b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CFF5739C47ABF9B9,
        GROUP_NAME,
        "count_rust_index_d_css_cff5739c47abf9b9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cff5739c47abf9b9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cff5739c47abf9b9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cff5739c47abf9b9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cff5739c47abf9b9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cff5739c47abf9b9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cff5739c47abf9b9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cff5739c47abf9b9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cff5739c47abf9b9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cff5739c47abf9b9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cff5739c47abf9b9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cff5739c47abf9b9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cff5739c47abf9b9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cff5739c47abf9b9)]
    fn rust_cff5739c47abf9b9(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cff5739c47abf9b9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cff5739c47abf9b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CFF5739C47ABF9B9,
        GROUP_NAME,
        "count_rust_index_d_css_cff5739c47abf9b9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cff5739c47abf9b9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cff5739c47abf9b9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cff5739c47abf9b9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cff5739c47abf9b9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cff5739c47abf9b9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cff5739c47abf9b9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cff5739c47abf9b9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cff5739c47abf9b9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cff5739c47abf9b9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cff5739c47abf9b9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cff5739c47abf9b9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cff5739c47abf9b9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cff5739c47abf9b9)]
    fn reference_cff5739c47abf9b9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cff5739c47abf9b9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_17e5ef3d349ece22(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_17E5EF3D349ECE22,
        GROUP_NAME,
        "count_javascript_d_17e5ef3d349ece22"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_17e5ef3d349ece22)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_17e5ef3d349ece22)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_17e5ef3d349ece22)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_17e5ef3d349ece22)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_17e5ef3d349ece22)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_17e5ef3d349ece22)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_17e5ef3d349ece22)]
    #[bench::zero_run(args = (7usize), setup = setup_native_17e5ef3d349ece22)]
    #[bench::space_run(args = (8usize), setup = setup_native_17e5ef3d349ece22)]
    #[bench::newline_run(args = (9usize), setup = setup_native_17e5ef3d349ece22)]
    #[bench::alternating(args = (10usize), setup = setup_native_17e5ef3d349ece22)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_17e5ef3d349ece22)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_17e5ef3d349ece22)]
    fn native_17e5ef3d349ece22(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_17e5ef3d349ece22"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_17e5ef3d349ece22(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_17E5EF3D349ECE22, GROUP_NAME, "count_rust_d_17e5ef3d349ece22")]
    #[bench::empty(args = (0usize), setup = setup_rust_17e5ef3d349ece22)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_17e5ef3d349ece22)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_17e5ef3d349ece22)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_17e5ef3d349ece22)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_17e5ef3d349ece22)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_17e5ef3d349ece22)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_17e5ef3d349ece22)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_17e5ef3d349ece22)]
    #[bench::space_run(args = (8usize), setup = setup_rust_17e5ef3d349ece22)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_17e5ef3d349ece22)]
    #[bench::alternating(args = (10usize), setup = setup_rust_17e5ef3d349ece22)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_17e5ef3d349ece22)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_17e5ef3d349ece22)]
    fn rust_17e5ef3d349ece22(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_17e5ef3d349ece22"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_17e5ef3d349ece22(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_17E5EF3D349ECE22,
        GROUP_NAME,
        "count_rust_d_17e5ef3d349ece22"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_17e5ef3d349ece22)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_17e5ef3d349ece22)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_17e5ef3d349ece22)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_17e5ef3d349ece22)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_17e5ef3d349ece22)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_17e5ef3d349ece22)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_17e5ef3d349ece22)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_17e5ef3d349ece22)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_17e5ef3d349ece22)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_17e5ef3d349ece22)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_17e5ef3d349ece22)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_17e5ef3d349ece22)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_17e5ef3d349ece22)]
    fn reference_17e5ef3d349ece22(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_17e5ef3d349ece22"
        );
        std::hint::black_box(result)
    }
    fn setup_native_65e24e3d60ccf537(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_65E24E3D60CCF537,
        GROUP_NAME,
        "count_javascript_s_65e24e3d60ccf537"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_65e24e3d60ccf537)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_65e24e3d60ccf537)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_65e24e3d60ccf537)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_65e24e3d60ccf537)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_65e24e3d60ccf537)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_65e24e3d60ccf537)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_65e24e3d60ccf537)]
    #[bench::zero_run(args = (7usize), setup = setup_native_65e24e3d60ccf537)]
    #[bench::space_run(args = (8usize), setup = setup_native_65e24e3d60ccf537)]
    #[bench::newline_run(args = (9usize), setup = setup_native_65e24e3d60ccf537)]
    #[bench::alternating(args = (10usize), setup = setup_native_65e24e3d60ccf537)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_65e24e3d60ccf537)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_65e24e3d60ccf537)]
    fn native_65e24e3d60ccf537(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_65e24e3d60ccf537"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_65e24e3d60ccf537(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_65E24E3D60CCF537, GROUP_NAME, "count_rust_s_65e24e3d60ccf537")]
    #[bench::empty(args = (0usize), setup = setup_rust_65e24e3d60ccf537)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_65e24e3d60ccf537)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_65e24e3d60ccf537)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_65e24e3d60ccf537)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_65e24e3d60ccf537)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_65e24e3d60ccf537)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_65e24e3d60ccf537)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_65e24e3d60ccf537)]
    #[bench::space_run(args = (8usize), setup = setup_rust_65e24e3d60ccf537)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_65e24e3d60ccf537)]
    #[bench::alternating(args = (10usize), setup = setup_rust_65e24e3d60ccf537)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_65e24e3d60ccf537)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_65e24e3d60ccf537)]
    fn rust_65e24e3d60ccf537(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_65e24e3d60ccf537"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_65e24e3d60ccf537(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_65E24E3D60CCF537,
        GROUP_NAME,
        "count_rust_s_65e24e3d60ccf537"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_65e24e3d60ccf537)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_65e24e3d60ccf537)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_65e24e3d60ccf537)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_65e24e3d60ccf537)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_65e24e3d60ccf537)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_65e24e3d60ccf537)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_65e24e3d60ccf537)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_65e24e3d60ccf537)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_65e24e3d60ccf537)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_65e24e3d60ccf537)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_65e24e3d60ccf537)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_65e24e3d60ccf537)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_65e24e3d60ccf537)]
    fn reference_65e24e3d60ccf537(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_65e24e3d60ccf537"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e7a3e95e0716972e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E7A3E95E0716972E,
        GROUP_NAME,
        "count_rust_pattern_e7a3e95e0716972e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e7a3e95e0716972e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e7a3e95e0716972e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e7a3e95e0716972e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e7a3e95e0716972e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e7a3e95e0716972e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e7a3e95e0716972e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e7a3e95e0716972e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e7a3e95e0716972e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e7a3e95e0716972e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e7a3e95e0716972e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e7a3e95e0716972e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e7a3e95e0716972e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e7a3e95e0716972e)]
    fn rust_e7a3e95e0716972e(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e7a3e95e0716972e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e7a3e95e0716972e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E7A3E95E0716972E,
        GROUP_NAME,
        "count_rust_pattern_e7a3e95e0716972e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e7a3e95e0716972e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e7a3e95e0716972e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e7a3e95e0716972e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e7a3e95e0716972e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e7a3e95e0716972e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e7a3e95e0716972e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e7a3e95e0716972e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e7a3e95e0716972e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e7a3e95e0716972e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e7a3e95e0716972e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e7a3e95e0716972e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e7a3e95e0716972e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e7a3e95e0716972e)]
    fn reference_e7a3e95e0716972e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e7a3e95e0716972e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6f16f1ed2bbd5c41(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6F16F1ED2BBD5C41,
        GROUP_NAME,
        "count_javascript_s_s_d_6f16f1ed2bbd5c41"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6f16f1ed2bbd5c41)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6f16f1ed2bbd5c41)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6f16f1ed2bbd5c41)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6f16f1ed2bbd5c41)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6f16f1ed2bbd5c41)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6f16f1ed2bbd5c41)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6f16f1ed2bbd5c41)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6f16f1ed2bbd5c41)]
    #[bench::space_run(args = (8usize), setup = setup_native_6f16f1ed2bbd5c41)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6f16f1ed2bbd5c41)]
    #[bench::alternating(args = (10usize), setup = setup_native_6f16f1ed2bbd5c41)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6f16f1ed2bbd5c41)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6f16f1ed2bbd5c41)]
    fn native_6f16f1ed2bbd5c41(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6f16f1ed2bbd5c41"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6f16f1ed2bbd5c41(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6F16F1ED2BBD5C41, GROUP_NAME, "count_rust_s_s_d_6f16f1ed2bbd5c41")]
    #[bench::empty(args = (0usize), setup = setup_rust_6f16f1ed2bbd5c41)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6f16f1ed2bbd5c41)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6f16f1ed2bbd5c41)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6f16f1ed2bbd5c41)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6f16f1ed2bbd5c41)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6f16f1ed2bbd5c41)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6f16f1ed2bbd5c41)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6f16f1ed2bbd5c41)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6f16f1ed2bbd5c41)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6f16f1ed2bbd5c41)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6f16f1ed2bbd5c41)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6f16f1ed2bbd5c41)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6f16f1ed2bbd5c41)]
    fn rust_6f16f1ed2bbd5c41(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6f16f1ed2bbd5c41"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6f16f1ed2bbd5c41(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6F16F1ED2BBD5C41,
        GROUP_NAME,
        "count_rust_s_s_d_6f16f1ed2bbd5c41"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6f16f1ed2bbd5c41)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6f16f1ed2bbd5c41)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6f16f1ed2bbd5c41)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6f16f1ed2bbd5c41)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6f16f1ed2bbd5c41)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6f16f1ed2bbd5c41)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6f16f1ed2bbd5c41)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6f16f1ed2bbd5c41)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6f16f1ed2bbd5c41)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6f16f1ed2bbd5c41)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6f16f1ed2bbd5c41)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6f16f1ed2bbd5c41)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6f16f1ed2bbd5c41)]
    fn reference_6f16f1ed2bbd5c41(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6f16f1ed2bbd5c41"
        );
        std::hint::black_box(result)
    }
    fn setup_native_27a4e642787aeee2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_27A4E642787AEEE2,
        GROUP_NAME,
        "count_javascript_s_27a4e642787aeee2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_27a4e642787aeee2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_27a4e642787aeee2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_27a4e642787aeee2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_27a4e642787aeee2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_27a4e642787aeee2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_27a4e642787aeee2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_27a4e642787aeee2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_27a4e642787aeee2)]
    #[bench::space_run(args = (8usize), setup = setup_native_27a4e642787aeee2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_27a4e642787aeee2)]
    #[bench::alternating(args = (10usize), setup = setup_native_27a4e642787aeee2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_27a4e642787aeee2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_27a4e642787aeee2)]
    fn native_27a4e642787aeee2(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_27a4e642787aeee2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_27a4e642787aeee2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_27A4E642787AEEE2, GROUP_NAME, "count_rust_s_27a4e642787aeee2")]
    #[bench::empty(args = (0usize), setup = setup_rust_27a4e642787aeee2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_27a4e642787aeee2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_27a4e642787aeee2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_27a4e642787aeee2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_27a4e642787aeee2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_27a4e642787aeee2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_27a4e642787aeee2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_27a4e642787aeee2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_27a4e642787aeee2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_27a4e642787aeee2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_27a4e642787aeee2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_27a4e642787aeee2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_27a4e642787aeee2)]
    fn rust_27a4e642787aeee2(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_27a4e642787aeee2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_27a4e642787aeee2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_27A4E642787AEEE2,
        GROUP_NAME,
        "count_rust_s_27a4e642787aeee2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_27a4e642787aeee2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_27a4e642787aeee2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_27a4e642787aeee2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_27a4e642787aeee2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_27a4e642787aeee2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_27a4e642787aeee2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_27a4e642787aeee2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_27a4e642787aeee2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_27a4e642787aeee2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_27a4e642787aeee2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_27a4e642787aeee2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_27a4e642787aeee2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_27a4e642787aeee2)]
    fn reference_27a4e642787aeee2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_27a4e642787aeee2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_65dee03d60ca0476(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_65DEE03D60CA0476,
        GROUP_NAME,
        "count_javascript_s_65dee03d60ca0476"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_65dee03d60ca0476)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_65dee03d60ca0476)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_65dee03d60ca0476)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_65dee03d60ca0476)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_65dee03d60ca0476)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_65dee03d60ca0476)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_65dee03d60ca0476)]
    #[bench::zero_run(args = (7usize), setup = setup_native_65dee03d60ca0476)]
    #[bench::space_run(args = (8usize), setup = setup_native_65dee03d60ca0476)]
    #[bench::newline_run(args = (9usize), setup = setup_native_65dee03d60ca0476)]
    #[bench::alternating(args = (10usize), setup = setup_native_65dee03d60ca0476)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_65dee03d60ca0476)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_65dee03d60ca0476)]
    fn native_65dee03d60ca0476(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_65dee03d60ca0476"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_65dee03d60ca0476(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_65DEE03D60CA0476, GROUP_NAME, "count_rust_s_65dee03d60ca0476")]
    #[bench::empty(args = (0usize), setup = setup_rust_65dee03d60ca0476)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_65dee03d60ca0476)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_65dee03d60ca0476)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_65dee03d60ca0476)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_65dee03d60ca0476)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_65dee03d60ca0476)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_65dee03d60ca0476)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_65dee03d60ca0476)]
    #[bench::space_run(args = (8usize), setup = setup_rust_65dee03d60ca0476)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_65dee03d60ca0476)]
    #[bench::alternating(args = (10usize), setup = setup_rust_65dee03d60ca0476)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_65dee03d60ca0476)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_65dee03d60ca0476)]
    fn rust_65dee03d60ca0476(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_65dee03d60ca0476"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_65dee03d60ca0476(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_65DEE03D60CA0476,
        GROUP_NAME,
        "count_rust_s_65dee03d60ca0476"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_65dee03d60ca0476)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_65dee03d60ca0476)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_65dee03d60ca0476)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_65dee03d60ca0476)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_65dee03d60ca0476)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_65dee03d60ca0476)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_65dee03d60ca0476)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_65dee03d60ca0476)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_65dee03d60ca0476)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_65dee03d60ca0476)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_65dee03d60ca0476)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_65dee03d60ca0476)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_65dee03d60ca0476)]
    fn reference_65dee03d60ca0476(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_65dee03d60ca0476"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8994743d75509cca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8994743D75509CCA,
        GROUP_NAME,
        "count_javascript_w_8994743d75509cca"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8994743d75509cca)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8994743d75509cca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8994743d75509cca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8994743d75509cca)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8994743d75509cca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8994743d75509cca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8994743d75509cca)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8994743d75509cca)]
    #[bench::space_run(args = (8usize), setup = setup_native_8994743d75509cca)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8994743d75509cca)]
    #[bench::alternating(args = (10usize), setup = setup_native_8994743d75509cca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8994743d75509cca)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8994743d75509cca)]
    fn native_8994743d75509cca(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8994743d75509cca"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8994743d75509cca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8994743D75509CCA, GROUP_NAME, "count_rust_w_8994743d75509cca")]
    #[bench::empty(args = (0usize), setup = setup_rust_8994743d75509cca)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8994743d75509cca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8994743d75509cca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8994743d75509cca)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8994743d75509cca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8994743d75509cca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8994743d75509cca)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8994743d75509cca)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8994743d75509cca)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8994743d75509cca)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8994743d75509cca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8994743d75509cca)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8994743d75509cca)]
    fn rust_8994743d75509cca(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8994743d75509cca"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8994743d75509cca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8994743D75509CCA,
        GROUP_NAME,
        "count_rust_w_8994743d75509cca"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8994743d75509cca)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8994743d75509cca)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8994743d75509cca)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8994743d75509cca)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8994743d75509cca)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8994743d75509cca)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8994743d75509cca)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8994743d75509cca)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8994743d75509cca)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8994743d75509cca)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8994743d75509cca)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8994743d75509cca)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8994743d75509cca)]
    fn reference_8994743d75509cca(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8994743d75509cca"
        );
        std::hint::black_box(result)
    }
    fn setup_native_af526d739ad6892e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AF526D739AD6892E,
        GROUP_NAME,
        "count_javascript_d_d_m_s_af526d739ad6892e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_af526d739ad6892e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_af526d739ad6892e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_af526d739ad6892e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_af526d739ad6892e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_af526d739ad6892e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_af526d739ad6892e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_af526d739ad6892e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_af526d739ad6892e)]
    #[bench::space_run(args = (8usize), setup = setup_native_af526d739ad6892e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_af526d739ad6892e)]
    #[bench::alternating(args = (10usize), setup = setup_native_af526d739ad6892e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_af526d739ad6892e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_af526d739ad6892e)]
    fn native_af526d739ad6892e(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_af526d739ad6892e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_af526d739ad6892e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AF526D739AD6892E,
        GROUP_NAME,
        "count_rust_d_d_m_s_af526d739ad6892e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_af526d739ad6892e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_af526d739ad6892e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_af526d739ad6892e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_af526d739ad6892e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_af526d739ad6892e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_af526d739ad6892e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_af526d739ad6892e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_af526d739ad6892e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_af526d739ad6892e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_af526d739ad6892e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_af526d739ad6892e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_af526d739ad6892e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_af526d739ad6892e)]
    fn rust_af526d739ad6892e(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_af526d739ad6892e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_af526d739ad6892e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AF526D739AD6892E,
        GROUP_NAME,
        "count_rust_d_d_m_s_af526d739ad6892e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_af526d739ad6892e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_af526d739ad6892e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_af526d739ad6892e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_af526d739ad6892e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_af526d739ad6892e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_af526d739ad6892e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_af526d739ad6892e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_af526d739ad6892e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_af526d739ad6892e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_af526d739ad6892e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_af526d739ad6892e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_af526d739ad6892e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_af526d739ad6892e)]
    fn reference_af526d739ad6892e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_af526d739ad6892e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2e927e72be6ac41a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2E927E72BE6AC41A,
        GROUP_NAME,
        "count_javascript_astro_2e927e72be6ac41a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2e927e72be6ac41a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2e927e72be6ac41a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2e927e72be6ac41a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2e927e72be6ac41a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2e927e72be6ac41a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2e927e72be6ac41a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2e927e72be6ac41a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2e927e72be6ac41a)]
    #[bench::space_run(args = (8usize), setup = setup_native_2e927e72be6ac41a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2e927e72be6ac41a)]
    #[bench::alternating(args = (10usize), setup = setup_native_2e927e72be6ac41a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2e927e72be6ac41a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2e927e72be6ac41a)]
    fn native_2e927e72be6ac41a(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2e927e72be6ac41a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2e927e72be6ac41a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2E927E72BE6AC41A, GROUP_NAME, "count_rust_astro_2e927e72be6ac41a")]
    #[bench::empty(args = (0usize), setup = setup_rust_2e927e72be6ac41a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2e927e72be6ac41a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2e927e72be6ac41a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2e927e72be6ac41a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2e927e72be6ac41a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2e927e72be6ac41a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2e927e72be6ac41a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2e927e72be6ac41a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2e927e72be6ac41a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2e927e72be6ac41a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2e927e72be6ac41a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2e927e72be6ac41a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2e927e72be6ac41a)]
    fn rust_2e927e72be6ac41a(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2e927e72be6ac41a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2e927e72be6ac41a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2E927E72BE6AC41A,
        GROUP_NAME,
        "count_rust_astro_2e927e72be6ac41a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2e927e72be6ac41a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2e927e72be6ac41a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2e927e72be6ac41a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2e927e72be6ac41a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2e927e72be6ac41a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2e927e72be6ac41a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2e927e72be6ac41a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2e927e72be6ac41a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2e927e72be6ac41a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2e927e72be6ac41a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2e927e72be6ac41a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2e927e72be6ac41a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2e927e72be6ac41a)]
    fn reference_2e927e72be6ac41a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2e927e72be6ac41a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4c71db48bc06a943(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4C71DB48BC06A943,
        GROUP_NAME,
        "count_javascript_s_important_4c71db48bc06a943"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4c71db48bc06a943)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4c71db48bc06a943)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4c71db48bc06a943)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4c71db48bc06a943)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4c71db48bc06a943)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4c71db48bc06a943)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4c71db48bc06a943)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4c71db48bc06a943)]
    #[bench::space_run(args = (8usize), setup = setup_native_4c71db48bc06a943)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4c71db48bc06a943)]
    #[bench::alternating(args = (10usize), setup = setup_native_4c71db48bc06a943)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4c71db48bc06a943)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4c71db48bc06a943)]
    fn native_4c71db48bc06a943(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4c71db48bc06a943"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4c71db48bc06a943(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4C71DB48BC06A943,
        GROUP_NAME,
        "count_rust_s_important_4c71db48bc06a943"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4c71db48bc06a943)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4c71db48bc06a943)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4c71db48bc06a943)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4c71db48bc06a943)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4c71db48bc06a943)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4c71db48bc06a943)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4c71db48bc06a943)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4c71db48bc06a943)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4c71db48bc06a943)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4c71db48bc06a943)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4c71db48bc06a943)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4c71db48bc06a943)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4c71db48bc06a943)]
    fn rust_4c71db48bc06a943(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4c71db48bc06a943"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4c71db48bc06a943(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4C71DB48BC06A943,
        GROUP_NAME,
        "count_rust_s_important_4c71db48bc06a943"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4c71db48bc06a943)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4c71db48bc06a943)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4c71db48bc06a943)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4c71db48bc06a943)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4c71db48bc06a943)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4c71db48bc06a943)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4c71db48bc06a943)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4c71db48bc06a943)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4c71db48bc06a943)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4c71db48bc06a943)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4c71db48bc06a943)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4c71db48bc06a943)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4c71db48bc06a943)]
    fn reference_4c71db48bc06a943(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4c71db48bc06a943"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a5d15d7695315ffb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A5D15D7695315FFB,
        GROUP_NAME,
        "count_javascript_s_a5d15d7695315ffb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a5d15d7695315ffb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a5d15d7695315ffb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a5d15d7695315ffb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a5d15d7695315ffb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a5d15d7695315ffb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a5d15d7695315ffb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a5d15d7695315ffb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a5d15d7695315ffb)]
    #[bench::space_run(args = (8usize), setup = setup_native_a5d15d7695315ffb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a5d15d7695315ffb)]
    #[bench::alternating(args = (10usize), setup = setup_native_a5d15d7695315ffb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a5d15d7695315ffb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a5d15d7695315ffb)]
    fn native_a5d15d7695315ffb(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a5d15d7695315ffb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a5d15d7695315ffb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A5D15D7695315FFB, GROUP_NAME, "count_rust_s_a5d15d7695315ffb")]
    #[bench::empty(args = (0usize), setup = setup_rust_a5d15d7695315ffb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a5d15d7695315ffb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a5d15d7695315ffb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a5d15d7695315ffb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a5d15d7695315ffb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a5d15d7695315ffb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a5d15d7695315ffb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a5d15d7695315ffb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a5d15d7695315ffb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a5d15d7695315ffb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a5d15d7695315ffb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a5d15d7695315ffb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a5d15d7695315ffb)]
    fn rust_a5d15d7695315ffb(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a5d15d7695315ffb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a5d15d7695315ffb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A5D15D7695315FFB,
        GROUP_NAME,
        "count_rust_s_a5d15d7695315ffb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a5d15d7695315ffb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a5d15d7695315ffb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a5d15d7695315ffb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a5d15d7695315ffb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a5d15d7695315ffb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a5d15d7695315ffb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a5d15d7695315ffb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a5d15d7695315ffb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a5d15d7695315ffb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a5d15d7695315ffb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a5d15d7695315ffb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a5d15d7695315ffb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a5d15d7695315ffb)]
    fn reference_a5d15d7695315ffb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a5d15d7695315ffb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b0f66b448160b3e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B0F66B448160B3E1,
        GROUP_NAME,
        "count_rust_pattern_b0f66b448160b3e1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b0f66b448160b3e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b0f66b448160b3e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b0f66b448160b3e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b0f66b448160b3e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b0f66b448160b3e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b0f66b448160b3e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b0f66b448160b3e1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b0f66b448160b3e1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b0f66b448160b3e1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b0f66b448160b3e1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b0f66b448160b3e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b0f66b448160b3e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b0f66b448160b3e1)]
    fn rust_b0f66b448160b3e1(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b0f66b448160b3e1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b0f66b448160b3e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B0F66B448160B3E1,
        GROUP_NAME,
        "count_rust_pattern_b0f66b448160b3e1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b0f66b448160b3e1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b0f66b448160b3e1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b0f66b448160b3e1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b0f66b448160b3e1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b0f66b448160b3e1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b0f66b448160b3e1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b0f66b448160b3e1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b0f66b448160b3e1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b0f66b448160b3e1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b0f66b448160b3e1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b0f66b448160b3e1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b0f66b448160b3e1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b0f66b448160b3e1)]
    fn reference_b0f66b448160b3e1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b0f66b448160b3e1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_457f8061c67bbe9f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_457F8061C67BBE9F,
        GROUP_NAME,
        "count_javascript_s_d_s_457f8061c67bbe9f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_457f8061c67bbe9f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_457f8061c67bbe9f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_457f8061c67bbe9f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_457f8061c67bbe9f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_457f8061c67bbe9f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_457f8061c67bbe9f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_457f8061c67bbe9f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_457f8061c67bbe9f)]
    #[bench::space_run(args = (8usize), setup = setup_native_457f8061c67bbe9f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_457f8061c67bbe9f)]
    #[bench::alternating(args = (10usize), setup = setup_native_457f8061c67bbe9f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_457f8061c67bbe9f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_457f8061c67bbe9f)]
    fn native_457f8061c67bbe9f(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_457f8061c67bbe9f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_457f8061c67bbe9f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_457F8061C67BBE9F, GROUP_NAME, "count_rust_s_d_s_457f8061c67bbe9f")]
    #[bench::empty(args = (0usize), setup = setup_rust_457f8061c67bbe9f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_457f8061c67bbe9f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_457f8061c67bbe9f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_457f8061c67bbe9f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_457f8061c67bbe9f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_457f8061c67bbe9f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_457f8061c67bbe9f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_457f8061c67bbe9f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_457f8061c67bbe9f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_457f8061c67bbe9f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_457f8061c67bbe9f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_457f8061c67bbe9f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_457f8061c67bbe9f)]
    fn rust_457f8061c67bbe9f(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_457f8061c67bbe9f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_457f8061c67bbe9f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_457F8061C67BBE9F,
        GROUP_NAME,
        "count_rust_s_d_s_457f8061c67bbe9f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_457f8061c67bbe9f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_457f8061c67bbe9f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_457f8061c67bbe9f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_457f8061c67bbe9f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_457f8061c67bbe9f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_457f8061c67bbe9f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_457f8061c67bbe9f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_457f8061c67bbe9f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_457f8061c67bbe9f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_457f8061c67bbe9f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_457f8061c67bbe9f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_457f8061c67bbe9f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_457f8061c67bbe9f)]
    fn reference_457f8061c67bbe9f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_457f8061c67bbe9f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6bc43ad48ef51bc0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6BC43AD48EF51BC0,
        GROUP_NAME,
        "count_javascript_s_d_s_6bc43ad48ef51bc0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6bc43ad48ef51bc0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6bc43ad48ef51bc0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6bc43ad48ef51bc0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6bc43ad48ef51bc0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6bc43ad48ef51bc0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6bc43ad48ef51bc0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6bc43ad48ef51bc0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6bc43ad48ef51bc0)]
    #[bench::space_run(args = (8usize), setup = setup_native_6bc43ad48ef51bc0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6bc43ad48ef51bc0)]
    #[bench::alternating(args = (10usize), setup = setup_native_6bc43ad48ef51bc0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6bc43ad48ef51bc0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6bc43ad48ef51bc0)]
    fn native_6bc43ad48ef51bc0(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6bc43ad48ef51bc0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6bc43ad48ef51bc0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6BC43AD48EF51BC0, GROUP_NAME, "count_rust_s_d_s_6bc43ad48ef51bc0")]
    #[bench::empty(args = (0usize), setup = setup_rust_6bc43ad48ef51bc0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6bc43ad48ef51bc0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6bc43ad48ef51bc0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6bc43ad48ef51bc0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6bc43ad48ef51bc0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6bc43ad48ef51bc0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6bc43ad48ef51bc0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6bc43ad48ef51bc0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6bc43ad48ef51bc0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6bc43ad48ef51bc0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6bc43ad48ef51bc0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6bc43ad48ef51bc0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6bc43ad48ef51bc0)]
    fn rust_6bc43ad48ef51bc0(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6bc43ad48ef51bc0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6bc43ad48ef51bc0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6BC43AD48EF51BC0,
        GROUP_NAME,
        "count_rust_s_d_s_6bc43ad48ef51bc0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6bc43ad48ef51bc0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6bc43ad48ef51bc0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6bc43ad48ef51bc0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6bc43ad48ef51bc0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6bc43ad48ef51bc0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6bc43ad48ef51bc0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6bc43ad48ef51bc0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6bc43ad48ef51bc0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6bc43ad48ef51bc0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6bc43ad48ef51bc0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6bc43ad48ef51bc0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6bc43ad48ef51bc0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6bc43ad48ef51bc0)]
    fn reference_6bc43ad48ef51bc0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6bc43ad48ef51bc0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5b9bc6ba73a0429c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5B9BC6BA73A0429C,
        GROUP_NAME,
        "count_javascript_s_d_d_m_5b9bc6ba73a0429c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5b9bc6ba73a0429c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5b9bc6ba73a0429c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5b9bc6ba73a0429c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5b9bc6ba73a0429c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5b9bc6ba73a0429c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5b9bc6ba73a0429c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5b9bc6ba73a0429c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5b9bc6ba73a0429c)]
    #[bench::space_run(args = (8usize), setup = setup_native_5b9bc6ba73a0429c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5b9bc6ba73a0429c)]
    #[bench::alternating(args = (10usize), setup = setup_native_5b9bc6ba73a0429c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5b9bc6ba73a0429c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5b9bc6ba73a0429c)]
    fn native_5b9bc6ba73a0429c(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5b9bc6ba73a0429c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5b9bc6ba73a0429c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5B9BC6BA73A0429C,
        GROUP_NAME,
        "count_rust_s_d_d_m_5b9bc6ba73a0429c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5b9bc6ba73a0429c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5b9bc6ba73a0429c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5b9bc6ba73a0429c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5b9bc6ba73a0429c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5b9bc6ba73a0429c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5b9bc6ba73a0429c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5b9bc6ba73a0429c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5b9bc6ba73a0429c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5b9bc6ba73a0429c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5b9bc6ba73a0429c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5b9bc6ba73a0429c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5b9bc6ba73a0429c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5b9bc6ba73a0429c)]
    fn rust_5b9bc6ba73a0429c(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5b9bc6ba73a0429c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5b9bc6ba73a0429c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5B9BC6BA73A0429C,
        GROUP_NAME,
        "count_rust_s_d_d_m_5b9bc6ba73a0429c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5b9bc6ba73a0429c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5b9bc6ba73a0429c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5b9bc6ba73a0429c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5b9bc6ba73a0429c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5b9bc6ba73a0429c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5b9bc6ba73a0429c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5b9bc6ba73a0429c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5b9bc6ba73a0429c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5b9bc6ba73a0429c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5b9bc6ba73a0429c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5b9bc6ba73a0429c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5b9bc6ba73a0429c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5b9bc6ba73a0429c)]
    fn reference_5b9bc6ba73a0429c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5b9bc6ba73a0429c"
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
                criterion::BenchmarkId::new(NATIVE_EE064F8F3461495E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ee064f8f3461495e(regime);
                    bencher.iter(|| native_ee064f8f3461495e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EE064F8F3461495E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ee064f8f3461495e(regime);
                    bencher.iter(|| rust_ee064f8f3461495e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EE064F8F3461495E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ee064f8f3461495e(regime);
                    bencher.iter(|| reference_ee064f8f3461495e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1AA181D91BE6A0FE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1aa181d91be6a0fe(regime);
                    bencher.iter(|| native_1aa181d91be6a0fe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1AA181D91BE6A0FE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1aa181d91be6a0fe(regime);
                    bencher.iter(|| rust_1aa181d91be6a0fe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1AA181D91BE6A0FE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1aa181d91be6a0fe(regime);
                    bencher.iter(|| reference_1aa181d91be6a0fe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_182DB77C5116D69F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_182db77c5116d69f(regime);
                    bencher.iter(|| native_182db77c5116d69f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_182DB77C5116D69F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_182db77c5116d69f(regime);
                    bencher.iter(|| rust_182db77c5116d69f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_182DB77C5116D69F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_182db77c5116d69f(regime);
                    bencher.iter(|| reference_182db77c5116d69f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_81692FEF836CDE8A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_81692fef836cde8a(regime);
                    bencher.iter(|| native_81692fef836cde8a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_81692FEF836CDE8A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_81692fef836cde8a(regime);
                    bencher.iter(|| rust_81692fef836cde8a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_81692FEF836CDE8A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_81692fef836cde8a(regime);
                    bencher.iter(|| reference_81692fef836cde8a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E3AACCD216985D5D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e3aaccd216985d5d(regime);
                    bencher.iter(|| native_e3aaccd216985d5d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E3AACCD216985D5D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e3aaccd216985d5d(regime);
                    bencher.iter(|| rust_e3aaccd216985d5d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E3AACCD216985D5D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e3aaccd216985d5d(regime);
                    bencher.iter(|| reference_e3aaccd216985d5d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_91475AE8B1983999.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_91475ae8b1983999(regime);
                    bencher.iter(|| native_91475ae8b1983999(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_91475AE8B1983999.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_91475ae8b1983999(regime);
                    bencher.iter(|| rust_91475ae8b1983999(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_91475AE8B1983999.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_91475ae8b1983999(regime);
                    bencher.iter(|| reference_91475ae8b1983999(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B8B788A903C35A5B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b8b788a903c35a5b(regime);
                    bencher.iter(|| native_b8b788a903c35a5b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B8B788A903C35A5B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b8b788a903c35a5b(regime);
                    bencher.iter(|| rust_b8b788a903c35a5b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B8B788A903C35A5B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b8b788a903c35a5b(regime);
                    bencher.iter(|| reference_b8b788a903c35a5b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0C7CF2FCD3107110.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0c7cf2fcd3107110(regime);
                    bencher.iter(|| native_0c7cf2fcd3107110(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0C7CF2FCD3107110.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0c7cf2fcd3107110(regime);
                    bencher.iter(|| rust_0c7cf2fcd3107110(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0C7CF2FCD3107110.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0c7cf2fcd3107110(regime);
                    bencher.iter(|| reference_0c7cf2fcd3107110(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_54A982D4AC984E4A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_54a982d4ac984e4a(regime);
                    bencher.iter(|| native_54a982d4ac984e4a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_54A982D4AC984E4A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_54a982d4ac984e4a(regime);
                    bencher.iter(|| rust_54a982d4ac984e4a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_54A982D4AC984E4A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_54a982d4ac984e4a(regime);
                    bencher.iter(|| reference_54a982d4ac984e4a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C4FD12806D309653.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c4fd12806d309653(regime);
                    bencher.iter(|| native_c4fd12806d309653(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C4FD12806D309653.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c4fd12806d309653(regime);
                    bencher.iter(|| rust_c4fd12806d309653(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C4FD12806D309653.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c4fd12806d309653(regime);
                    bencher.iter(|| reference_c4fd12806d309653(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_51256A3AE72ED159.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_51256a3ae72ed159(regime);
                    bencher.iter(|| native_51256a3ae72ed159(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_51256A3AE72ED159.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_51256a3ae72ed159(regime);
                    bencher.iter(|| rust_51256a3ae72ed159(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_51256A3AE72ED159.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_51256a3ae72ed159(regime);
                    bencher.iter(|| reference_51256a3ae72ed159(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CA32B86630561DE4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ca32b86630561de4(regime);
                    bencher.iter(|| native_ca32b86630561de4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CA32B86630561DE4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ca32b86630561de4(regime);
                    bencher.iter(|| rust_ca32b86630561de4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CA32B86630561DE4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ca32b86630561de4(regime);
                    bencher.iter(|| reference_ca32b86630561de4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E0B3F384E4333045.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e0b3f384e4333045(regime);
                    bencher.iter(|| native_e0b3f384e4333045(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E0B3F384E4333045.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e0b3f384e4333045(regime);
                    bencher.iter(|| rust_e0b3f384e4333045(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E0B3F384E4333045.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e0b3f384e4333045(regime);
                    bencher.iter(|| reference_e0b3f384e4333045(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5D77533A13973A25.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5d77533a13973a25(regime);
                    bencher.iter(|| rust_5d77533a13973a25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5D77533A13973A25.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5d77533a13973a25(regime);
                    bencher.iter(|| reference_5d77533a13973a25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D0AC92E4B2C50531.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d0ac92e4b2c50531(regime);
                    bencher.iter(|| native_d0ac92e4b2c50531(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D0AC92E4B2C50531.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d0ac92e4b2c50531(regime);
                    bencher.iter(|| rust_d0ac92e4b2c50531(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D0AC92E4B2C50531.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d0ac92e4b2c50531(regime);
                    bencher.iter(|| reference_d0ac92e4b2c50531(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1BC66775C0D076F7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1bc66775c0d076f7(regime);
                    bencher.iter(|| native_1bc66775c0d076f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1BC66775C0D076F7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1bc66775c0d076f7(regime);
                    bencher.iter(|| rust_1bc66775c0d076f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1BC66775C0D076F7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1bc66775c0d076f7(regime);
                    bencher.iter(|| reference_1bc66775c0d076f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CFF5739C47ABF9B9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cff5739c47abf9b9(regime);
                    bencher.iter(|| native_cff5739c47abf9b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CFF5739C47ABF9B9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cff5739c47abf9b9(regime);
                    bencher.iter(|| rust_cff5739c47abf9b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CFF5739C47ABF9B9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cff5739c47abf9b9(regime);
                    bencher.iter(|| reference_cff5739c47abf9b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_17E5EF3D349ECE22.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_17e5ef3d349ece22(regime);
                    bencher.iter(|| native_17e5ef3d349ece22(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_17E5EF3D349ECE22.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_17e5ef3d349ece22(regime);
                    bencher.iter(|| rust_17e5ef3d349ece22(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_17E5EF3D349ECE22.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_17e5ef3d349ece22(regime);
                    bencher.iter(|| reference_17e5ef3d349ece22(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_65E24E3D60CCF537.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_65e24e3d60ccf537(regime);
                    bencher.iter(|| native_65e24e3d60ccf537(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_65E24E3D60CCF537.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_65e24e3d60ccf537(regime);
                    bencher.iter(|| rust_65e24e3d60ccf537(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_65E24E3D60CCF537.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_65e24e3d60ccf537(regime);
                    bencher.iter(|| reference_65e24e3d60ccf537(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E7A3E95E0716972E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e7a3e95e0716972e(regime);
                    bencher.iter(|| rust_e7a3e95e0716972e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E7A3E95E0716972E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e7a3e95e0716972e(regime);
                    bencher.iter(|| reference_e7a3e95e0716972e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6F16F1ED2BBD5C41.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6f16f1ed2bbd5c41(regime);
                    bencher.iter(|| native_6f16f1ed2bbd5c41(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6F16F1ED2BBD5C41.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6f16f1ed2bbd5c41(regime);
                    bencher.iter(|| rust_6f16f1ed2bbd5c41(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6F16F1ED2BBD5C41.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6f16f1ed2bbd5c41(regime);
                    bencher.iter(|| reference_6f16f1ed2bbd5c41(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_27A4E642787AEEE2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_27a4e642787aeee2(regime);
                    bencher.iter(|| native_27a4e642787aeee2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_27A4E642787AEEE2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_27a4e642787aeee2(regime);
                    bencher.iter(|| rust_27a4e642787aeee2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_27A4E642787AEEE2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_27a4e642787aeee2(regime);
                    bencher.iter(|| reference_27a4e642787aeee2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_65DEE03D60CA0476.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_65dee03d60ca0476(regime);
                    bencher.iter(|| native_65dee03d60ca0476(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_65DEE03D60CA0476.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_65dee03d60ca0476(regime);
                    bencher.iter(|| rust_65dee03d60ca0476(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_65DEE03D60CA0476.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_65dee03d60ca0476(regime);
                    bencher.iter(|| reference_65dee03d60ca0476(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8994743D75509CCA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8994743d75509cca(regime);
                    bencher.iter(|| native_8994743d75509cca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8994743D75509CCA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8994743d75509cca(regime);
                    bencher.iter(|| rust_8994743d75509cca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8994743D75509CCA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8994743d75509cca(regime);
                    bencher.iter(|| reference_8994743d75509cca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AF526D739AD6892E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_af526d739ad6892e(regime);
                    bencher.iter(|| native_af526d739ad6892e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AF526D739AD6892E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_af526d739ad6892e(regime);
                    bencher.iter(|| rust_af526d739ad6892e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AF526D739AD6892E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_af526d739ad6892e(regime);
                    bencher.iter(|| reference_af526d739ad6892e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2E927E72BE6AC41A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2e927e72be6ac41a(regime);
                    bencher.iter(|| native_2e927e72be6ac41a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2E927E72BE6AC41A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2e927e72be6ac41a(regime);
                    bencher.iter(|| rust_2e927e72be6ac41a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2E927E72BE6AC41A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2e927e72be6ac41a(regime);
                    bencher.iter(|| reference_2e927e72be6ac41a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4C71DB48BC06A943.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4c71db48bc06a943(regime);
                    bencher.iter(|| native_4c71db48bc06a943(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4C71DB48BC06A943.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4c71db48bc06a943(regime);
                    bencher.iter(|| rust_4c71db48bc06a943(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4C71DB48BC06A943.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4c71db48bc06a943(regime);
                    bencher.iter(|| reference_4c71db48bc06a943(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A5D15D7695315FFB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a5d15d7695315ffb(regime);
                    bencher.iter(|| native_a5d15d7695315ffb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A5D15D7695315FFB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a5d15d7695315ffb(regime);
                    bencher.iter(|| rust_a5d15d7695315ffb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A5D15D7695315FFB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a5d15d7695315ffb(regime);
                    bencher.iter(|| reference_a5d15d7695315ffb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B0F66B448160B3E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b0f66b448160b3e1(regime);
                    bencher.iter(|| rust_b0f66b448160b3e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B0F66B448160B3E1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b0f66b448160b3e1(regime);
                    bencher.iter(|| reference_b0f66b448160b3e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_457F8061C67BBE9F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_457f8061c67bbe9f(regime);
                    bencher.iter(|| native_457f8061c67bbe9f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_457F8061C67BBE9F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_457f8061c67bbe9f(regime);
                    bencher.iter(|| rust_457f8061c67bbe9f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_457F8061C67BBE9F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_457f8061c67bbe9f(regime);
                    bencher.iter(|| reference_457f8061c67bbe9f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6BC43AD48EF51BC0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6bc43ad48ef51bc0(regime);
                    bencher.iter(|| native_6bc43ad48ef51bc0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6BC43AD48EF51BC0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6bc43ad48ef51bc0(regime);
                    bencher.iter(|| rust_6bc43ad48ef51bc0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6BC43AD48EF51BC0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6bc43ad48ef51bc0(regime);
                    bencher.iter(|| reference_6bc43ad48ef51bc0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5B9BC6BA73A0429C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5b9bc6ba73a0429c(regime);
                    bencher.iter(|| native_5b9bc6ba73a0429c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5B9BC6BA73A0429C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5b9bc6ba73a0429c(regime);
                    bencher.iter(|| rust_5b9bc6ba73a0429c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5B9BC6BA73A0429C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5b9bc6ba73a0429c(regime);
                    bencher.iter(|| reference_5b9bc6ba73a0429c(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_EE064F8F3461495E , RUST_EE064F8F3461495E , REFERENCE_EE064F8F3461495E , NATIVE_1AA181D91BE6A0FE , RUST_1AA181D91BE6A0FE , REFERENCE_1AA181D91BE6A0FE , NATIVE_182DB77C5116D69F , RUST_182DB77C5116D69F , REFERENCE_182DB77C5116D69F , NATIVE_81692FEF836CDE8A , RUST_81692FEF836CDE8A , REFERENCE_81692FEF836CDE8A , NATIVE_E3AACCD216985D5D , RUST_E3AACCD216985D5D , REFERENCE_E3AACCD216985D5D , NATIVE_91475AE8B1983999 , RUST_91475AE8B1983999 , REFERENCE_91475AE8B1983999 , NATIVE_B8B788A903C35A5B , RUST_B8B788A903C35A5B , REFERENCE_B8B788A903C35A5B , NATIVE_0C7CF2FCD3107110 , RUST_0C7CF2FCD3107110 , REFERENCE_0C7CF2FCD3107110 , NATIVE_54A982D4AC984E4A , RUST_54A982D4AC984E4A , REFERENCE_54A982D4AC984E4A , NATIVE_C4FD12806D309653 , RUST_C4FD12806D309653 , REFERENCE_C4FD12806D309653 , NATIVE_51256A3AE72ED159 , RUST_51256A3AE72ED159 , REFERENCE_51256A3AE72ED159 , NATIVE_CA32B86630561DE4 , RUST_CA32B86630561DE4 , REFERENCE_CA32B86630561DE4 , NATIVE_E0B3F384E4333045 , RUST_E0B3F384E4333045 , REFERENCE_E0B3F384E4333045 , RUST_5D77533A13973A25 , REFERENCE_5D77533A13973A25 , NATIVE_D0AC92E4B2C50531 , RUST_D0AC92E4B2C50531 , REFERENCE_D0AC92E4B2C50531 , NATIVE_1BC66775C0D076F7 , RUST_1BC66775C0D076F7 , REFERENCE_1BC66775C0D076F7 , NATIVE_CFF5739C47ABF9B9 , RUST_CFF5739C47ABF9B9 , REFERENCE_CFF5739C47ABF9B9 , NATIVE_17E5EF3D349ECE22 , RUST_17E5EF3D349ECE22 , REFERENCE_17E5EF3D349ECE22 , NATIVE_65E24E3D60CCF537 , RUST_65E24E3D60CCF537 , REFERENCE_65E24E3D60CCF537 , RUST_E7A3E95E0716972E , REFERENCE_E7A3E95E0716972E , NATIVE_6F16F1ED2BBD5C41 , RUST_6F16F1ED2BBD5C41 , REFERENCE_6F16F1ED2BBD5C41 , NATIVE_27A4E642787AEEE2 , RUST_27A4E642787AEEE2 , REFERENCE_27A4E642787AEEE2 , NATIVE_65DEE03D60CA0476 , RUST_65DEE03D60CA0476 , REFERENCE_65DEE03D60CA0476 , NATIVE_8994743D75509CCA , RUST_8994743D75509CCA , REFERENCE_8994743D75509CCA , NATIVE_AF526D739AD6892E , RUST_AF526D739AD6892E , REFERENCE_AF526D739AD6892E , NATIVE_2E927E72BE6AC41A , RUST_2E927E72BE6AC41A , REFERENCE_2E927E72BE6AC41A , NATIVE_4C71DB48BC06A943 , RUST_4C71DB48BC06A943 , REFERENCE_4C71DB48BC06A943 , NATIVE_A5D15D7695315FFB , RUST_A5D15D7695315FFB , REFERENCE_A5D15D7695315FFB , RUST_B0F66B448160B3E1 , REFERENCE_B0F66B448160B3E1 , NATIVE_457F8061C67BBE9F , RUST_457F8061C67BBE9F , REFERENCE_457F8061C67BBE9F , NATIVE_6BC43AD48EF51BC0 , RUST_6BC43AD48EF51BC0 , REFERENCE_6BC43AD48EF51BC0 , NATIVE_5B9BC6BA73A0429C , RUST_5B9BC6BA73A0429C , REFERENCE_5B9BC6BA73A0429C] , } , } ,);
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
