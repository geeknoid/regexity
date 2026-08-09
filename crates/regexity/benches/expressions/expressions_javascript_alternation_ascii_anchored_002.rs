//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_alternation_ascii_anchored_002";
regexity::regex!(Native0, "^__(?:dir|file)name$", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^__(?:dir|file)name$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^For(?:In|Of)Statement$", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^For(?:In|Of)Statement$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "^view-transition-(?:group|image-pair|old|new)$",
    dialect = JavaScript
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "^view-transition-(?:group|image-pair|old|new)$",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "^```(?:js|python|java|csharp)\\n",
    dialect = JavaScript
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^```(?:js|python|java|csharp)\\n", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "^ng-(?:if|show|hide|class|style|model-options)$",
    dialect = JavaScript
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "^ng-(?:if|show|hide|class|style|model-options)$",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "^(is[A-Z]|_)|^(visible|version|uuid|name|opacity|userData)$",
    dialect = JavaScript
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "^(is[A-Z]|_)|^(visible|version|uuid|name|opacity|userData)$",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "^[a-z_$][a-z0-9_$]|^[1-9][0-9]",
    dialect = JavaScript
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^[a-z_$][a-z0-9_$]|^[1-9][0-9]", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "^(?:[a-zA-Z]:[\\\\/]|\\.{0,2}\\/)",
    dialect = JavaScript
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^(?:[a-zA-Z]:[\\\\/]|\\.{0,2}\\/)", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "^(?:[A-Za-z]:[\\\\/]|\\\\\\\\|\\/)",
    dialect = JavaScript
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^(?:[A-Za-z]:[\\\\/]|\\\\\\\\|\\/)", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "^(?:[a-zA-Z]+?Statement|ArrowFunctionExpression|FunctionExpression|ClassExpression)$",
    dialect = JavaScript
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "^(?:[a-zA-Z]+?Statement|ArrowFunctionExpression|FunctionExpression|ClassExpression)$",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "^(?:(?:Do)?While|For(?:In|Of)?|Switch)Statement$",
    dialect = JavaScript
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "^(?:(?:Do)?While|For(?:In|Of)?|Switch)Statement$",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "^(?:(?:git\\+)?(?:ssh|https?|file)|git):\\/\\/",
    dialect = JavaScript
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "^(?:(?:git\\+)?(?:ssh|https?|file)|git):\\/\\/",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "^(?:(?:git\\+)?(?:ssh|https?|file)|git|github|gitlab|bitbucket|gist):$",
    dialect = JavaScript
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "^(?:(?:git\\+)?(?:ssh|https?|file)|git|github|gitlab|bitbucket|gist):$",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "^BlockStatement$|^SwitchStatement$|^For(?:In|Of)?Statement$",
    dialect = JavaScript
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "^BlockStatement$|^SwitchStatement$|^For(?:In|Of)?Statement$",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^(?:<[%?]|[%?]>)", dialect = JavaScript);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^(?:<[%?]|[%?]>)", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "^(?:eslint[- ]|(?:globals?|exported) )",
    dialect = JavaScript
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "^(?:eslint[- ]|(?:globals?|exported) )",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "^(?:is[A-Z]|_)|^(?:id|uuid|version|type|userData|clippingPlanes)$",
    dialect = JavaScript
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "^(?:is[A-Z]|_)|^(?:id|uuid|version|type|userData|clippingPlanes)$",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "^(?:\\.\\.?(?:\\/|$)|\\/|[A-Z]:|\\\\\\\\)",
    dialect = JavaScript
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "^(?:\\.\\.?(?:\\/|$)|\\/|[A-Z]:|\\\\\\\\)",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "^(?:\\.\\.?(?:\\/|$)|\\/|[A-Za-z]:[\\\\/]|#)",
    dialect = JavaScript
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "^(?:\\.\\.?(?:\\/|$)|\\/|[A-Za-z]:[\\\\/]|#)",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "^(?:Border(?:Top|Right|Bottom|Left)?(?:Width|)|(?:Margin|Padding)?(?:Top|Right|Bottom|Left)?|(?:Min|Max)?(?:Width|Height))$",
    dialect = JavaScript
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "^(?:Border(?:Top|Right|Bottom|Left)?(?:Width|)|(?:Margin|Padding)?(?:Top|Right|Bottom|Left)?|(?:Min|Max)?(?:Width|Height))$",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "^(?:prefers-(?:color-scheme|reduced-motion)|color-gamut)$",
    dialect = JavaScript
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "^(?:prefers-(?:color-scheme|reduced-motion)|color-gamut)$",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "^(?:set(?:Interval|Timeout)|execScript)$",
    dialect = JavaScript
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "^(?:set(?:Interval|Timeout)|execScript)$",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "^(?:Function(?:Declaration|Expression)|ArrowFunctionExpression)$",
    dialect = JavaScript
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "^(?:Function(?:Declaration|Expression)|ArrowFunctionExpression)$",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "^(?:(?:define|delete)Property|set(?:PrototypeOf)?)$",
    dialect = JavaScript
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "^(?:(?:define|delete)Property|set(?:PrototypeOf)?)$",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "^(?:(?:Function|Class)(?:Declaration|Expression)|ArrowFunctionExpression|CatchClause|ImportDeclaration|ExportNamedDeclaration)$",
    dialect = JavaScript
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "^(?:(?:Function|Class)(?:Declaration|Expression)|ArrowFunctionExpression|CatchClause|ImportDeclaration|ExportNamedDeclaration)$",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "^(?:(?:DoWhile|For|ForIn|ForOf|If|Labeled|While)Statement|Export(?:Default|Named)Declaration)$",
    dialect = JavaScript
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "^(?:(?:DoWhile|For|ForIn|ForOf|If|Labeled|While)Statement|Export(?:Default|Named)Declaration)$",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^(?:$|\\?)", dialect = JavaScript);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^(?:$|\\?)", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^(?:[<>]|[!=]=)=?$", dialect = JavaScript);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^(?:[<>]|[!=]=)=?$", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^[A-Z]|^[$_]+$", dialect = JavaScript);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^[A-Z]|^[$_]+$", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "^(?:[./\\\\]|~[/\\\\]|[a-z]:)",
    dialect = JavaScript
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^(?:[./\\\\]|~[/\\\\]|[a-z]:)", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^(?:[./]|~\\/|[a-z]:)", dialect = JavaScript);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^(?:[./]|~\\/|[a-z]:)", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^(?:[./\\\\]|~\\/|[a-z]:)", dialect = JavaScript);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^(?:[./\\\\]|~\\/|[a-z]:)", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 12348usize,
        id: "6743832097875d73",
        pattern: "^__(?:dir|file)name$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/no-path-concat.js",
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
        index: 10718usize,
        id: "b6a37252474ccbe1",
        pattern: "^For(?:In|Of)Statement$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/no-shadow.js",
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
        index: 12939usize,
        id: "a2a97970cda009ff",
        pattern: "^view-transition-(?:group|image-pair|old|new)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/CssParser.js",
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
        index: 12366usize,
        id: "8e18a5bd4e8b636d",
        pattern: "^```(?:js|python|java|csharp)\\n",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright-core/src/tools/backend/response.ts",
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
        index: 12732usize,
        id: "82406ac5b49ea8f8",
        pattern: "^ng-(?:if|show|hide|class|style|model-options)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-html/embed/angular-attributes.js",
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
        index: 10209usize,
        id: "b38f839b4410ed9c",
        pattern: "^(is[A-Z]|_)|^(visible|version|uuid|name|opacity|userData)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/renderers/common/RenderObject.js",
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
        index: 11660usize,
        id: "0598679b571fb392",
        pattern: "^[a-z_$][a-z0-9_$]|^[1-9][0-9]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/optimize/MangleExportsPlugin.js",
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
        index: 9156usize,
        id: "44dc762396aed4d5",
        pattern: "^(?:[a-zA-Z]:[\\\\/]|\\.{0,2}\\/)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/plugin-file/sources/constants.ts",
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
        index: 9143usize,
        id: "9692bf21faff0683",
        pattern: "^(?:[A-Za-z]:[\\\\/]|\\\\\\\\|\\/)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/schemas/plugins/asset/AssetGeneratorOptions.check.js",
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
        index: 9155usize,
        id: "e1335c16f25eafdf",
        pattern: "^(?:[a-zA-Z]+?Statement|ArrowFunctionExpression|FunctionExpression|ClassExpression)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/no-return-assign.js",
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
        index: 9016usize,
        id: "925f77f607da1017",
        pattern: "^(?:(?:Do)?While|For(?:In|Of)?|Switch)Statement$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/shared/ast-utils.js",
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
        index: 9023usize,
        id: "86c52d907dd745bf",
        pattern: "^(?:(?:git\\+)?(?:ssh|https?|file)|git):\\/\\/",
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
        index: 9024usize,
        id: "8cc6600fc31d673f",
        pattern: "^(?:(?:git\\+)?(?:ssh|https?|file)|git|github|gitlab|bitbucket|gist):$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/sharing/utils.js",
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
        index: 10680usize,
        id: "e682f4760e0d2b79",
        pattern: "^BlockStatement$|^SwitchStatement$|^For(?:In|Of)?Statement$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/ssr/ssrTransform.ts",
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
        index: 9077usize,
        id: "2f763391effb9137",
        pattern: "^(?:<[%?]|[%?]>)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/manual/resources/prettify.js",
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
        index: 9260usize,
        id: "e938cf438c239225",
        pattern: "^(?:eslint[- ]|(?:globals?|exported) )",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/utils/ast-utils.js",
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
        index: 9290usize,
        id: "2f1d3418cbdc0fc2",
        pattern: "^(?:is[A-Z]|_)|^(?:id|uuid|version|type|userData|clippingPlanes)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/materials/nodes/NodeMaterial.js",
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
        index: 9172usize,
        id: "f33ca0939be21ce4",
        pattern: "^(?:\\.\\.?(?:\\/|$)|\\/|[A-Z]:|\\\\\\\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/sharing/ConsumeSharedPlugin.js",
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
        index: 9173usize,
        id: "04fb95527461584c",
        pattern: "^(?:\\.\\.?(?:\\/|$)|\\/|[A-Za-z]:[\\\\/]|#)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/WebpackOptionsApply.js",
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
        index: 9092usize,
        id: "5fe64bfba32d5c6b",
        pattern: "^(?:Border(?:Top|Right|Bottom|Left)?(?:Width|)|(?:Margin|Padding)?(?:Top|Right|Bottom|Left)?|(?:Min|Max)?(?:Width|Height))$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jquery/jquery/blob/71c0dd14927c41d1aab5ce5ef2687d7808a4186b/src/css/isAutoPx.js",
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
        index: 9303usize,
        id: "12a850f307804e13",
        pattern: "^(?:prefers-(?:color-scheme|reduced-motion)|color-gamut)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/puppeteer/puppeteer/blob/18d58ff50af8075115c1c15916c97c16fac45796/packages/puppeteer-core/src/cdp/EmulationManager.ts",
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
        index: 9310usize,
        id: "78a3a226f86e6c5b",
        pattern: "^(?:set(?:Interval|Timeout)|execScript)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/no-implied-eval.js",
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
        index: 9106usize,
        id: "7af18655638efbea",
        pattern: "^(?:Function(?:Declaration|Expression)|ArrowFunctionExpression)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/utils/ast-utils.js",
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
        index: 9022usize,
        id: "9cadced14e3370d6",
        pattern: "^(?:(?:define|delete)Property|set(?:PrototypeOf)?)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/no-import-assign.js",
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
        index: 9018usize,
        id: "804583d1d668dfb2",
        pattern: "^(?:(?:Function|Class)(?:Declaration|Expression)|ArrowFunctionExpression|CatchClause|ImportDeclaration|ExportNamedDeclaration)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/no-shadow.js",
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
        index: 9017usize,
        id: "904d30ca44947c90",
        pattern: "^(?:(?:DoWhile|For|ForIn|ForOf|If|Labeled|While)Statement|Export(?:Default|Named)Declaration)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/max-statements-per-line.js",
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
        index: 9011usize,
        id: "99e653379310c6fa",
        pattern: "^(?:$|\\?)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/NormalModuleFactory.js",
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
        index: 9139usize,
        id: "204cf5e9529d6f6c",
        pattern: "^(?:[<>]|[!=]=)=?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/use-isnan.js",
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
        index: 11166usize,
        id: "31e2ff51cc9740fb",
        pattern: "^[A-Z]|^[$_]+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-js/print/member-chain.js",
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
        index: 9134usize,
        id: "f2e1c11247369535",
        pattern: "^(?:[./\\\\]|~[/\\\\]|[a-z]:)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/deps/status/src/checkDepsStatus.ts",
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
        index: 9136usize,
        id: "4e4e9e46128dd587",
        pattern: "^(?:[./]|~\\/|[a-z]:)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/installing/commands/src/link.ts",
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
        index: 9135usize,
        id: "6851a8e78cd63dcf",
        pattern: "^(?:[./\\\\]|~\\/|[a-z]:)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/installing/commands/src/link.ts",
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
    fn setup_rust_6743832097875d73(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6743832097875D73,
        GROUP_NAME,
        "count_rust_dir_file_name_6743832097875d73"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6743832097875d73)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6743832097875d73)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6743832097875d73)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6743832097875d73)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6743832097875d73)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6743832097875d73)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6743832097875d73)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6743832097875d73)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6743832097875d73)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6743832097875d73)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6743832097875d73)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6743832097875d73)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6743832097875d73)]
    fn rust_6743832097875d73(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6743832097875d73"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6743832097875d73(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6743832097875D73,
        GROUP_NAME,
        "count_rust_dir_file_name_6743832097875d73"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6743832097875d73)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6743832097875d73)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6743832097875d73)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6743832097875d73)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6743832097875d73)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6743832097875d73)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6743832097875d73)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6743832097875d73)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6743832097875d73)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6743832097875d73)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6743832097875d73)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6743832097875d73)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6743832097875d73)]
    fn reference_6743832097875d73(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6743832097875d73"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b6a37252474ccbe1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B6A37252474CCBE1,
        GROUP_NAME,
        "count_rust_for_in_of_statement_b6a37252474ccbe1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b6a37252474ccbe1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b6a37252474ccbe1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b6a37252474ccbe1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b6a37252474ccbe1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b6a37252474ccbe1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b6a37252474ccbe1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b6a37252474ccbe1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b6a37252474ccbe1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b6a37252474ccbe1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b6a37252474ccbe1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b6a37252474ccbe1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b6a37252474ccbe1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b6a37252474ccbe1)]
    fn rust_b6a37252474ccbe1(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b6a37252474ccbe1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b6a37252474ccbe1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B6A37252474CCBE1,
        GROUP_NAME,
        "count_rust_for_in_of_statement_b6a37252474ccbe1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b6a37252474ccbe1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b6a37252474ccbe1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b6a37252474ccbe1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b6a37252474ccbe1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b6a37252474ccbe1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b6a37252474ccbe1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b6a37252474ccbe1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b6a37252474ccbe1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b6a37252474ccbe1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b6a37252474ccbe1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b6a37252474ccbe1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b6a37252474ccbe1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b6a37252474ccbe1)]
    fn reference_b6a37252474ccbe1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b6a37252474ccbe1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a2a97970cda009ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A2A97970CDA009FF,
        GROUP_NAME,
        "count_rust_view_transition_group_image_a2a97970cda009ff"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a2a97970cda009ff)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a2a97970cda009ff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a2a97970cda009ff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a2a97970cda009ff)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a2a97970cda009ff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a2a97970cda009ff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a2a97970cda009ff)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a2a97970cda009ff)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a2a97970cda009ff)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a2a97970cda009ff)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a2a97970cda009ff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a2a97970cda009ff)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a2a97970cda009ff)]
    fn rust_a2a97970cda009ff(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a2a97970cda009ff"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a2a97970cda009ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A2A97970CDA009FF,
        GROUP_NAME,
        "count_rust_view_transition_group_image_a2a97970cda009ff"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a2a97970cda009ff)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a2a97970cda009ff)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a2a97970cda009ff)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a2a97970cda009ff)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a2a97970cda009ff)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a2a97970cda009ff)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a2a97970cda009ff)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a2a97970cda009ff)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a2a97970cda009ff)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a2a97970cda009ff)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a2a97970cda009ff)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a2a97970cda009ff)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a2a97970cda009ff)]
    fn reference_a2a97970cda009ff(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a2a97970cda009ff"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8e18a5bd4e8b636d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8E18A5BD4E8B636D,
        GROUP_NAME,
        "count_rust_js_python_java_csharp_8e18a5bd4e8b636d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8e18a5bd4e8b636d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8e18a5bd4e8b636d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8e18a5bd4e8b636d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8e18a5bd4e8b636d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8e18a5bd4e8b636d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8e18a5bd4e8b636d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8e18a5bd4e8b636d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8e18a5bd4e8b636d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8e18a5bd4e8b636d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8e18a5bd4e8b636d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8e18a5bd4e8b636d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8e18a5bd4e8b636d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8e18a5bd4e8b636d)]
    fn rust_8e18a5bd4e8b636d(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8e18a5bd4e8b636d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8e18a5bd4e8b636d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8E18A5BD4E8B636D,
        GROUP_NAME,
        "count_rust_js_python_java_csharp_8e18a5bd4e8b636d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8e18a5bd4e8b636d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8e18a5bd4e8b636d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8e18a5bd4e8b636d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8e18a5bd4e8b636d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8e18a5bd4e8b636d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8e18a5bd4e8b636d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8e18a5bd4e8b636d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8e18a5bd4e8b636d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8e18a5bd4e8b636d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8e18a5bd4e8b636d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8e18a5bd4e8b636d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8e18a5bd4e8b636d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8e18a5bd4e8b636d)]
    fn reference_8e18a5bd4e8b636d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8e18a5bd4e8b636d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_82406ac5b49ea8f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_82406AC5B49EA8F8,
        GROUP_NAME,
        "count_rust_ng_if_show_hide_82406ac5b49ea8f8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_82406ac5b49ea8f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_82406ac5b49ea8f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_82406ac5b49ea8f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_82406ac5b49ea8f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_82406ac5b49ea8f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_82406ac5b49ea8f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_82406ac5b49ea8f8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_82406ac5b49ea8f8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_82406ac5b49ea8f8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_82406ac5b49ea8f8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_82406ac5b49ea8f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_82406ac5b49ea8f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_82406ac5b49ea8f8)]
    fn rust_82406ac5b49ea8f8(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_82406ac5b49ea8f8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_82406ac5b49ea8f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_82406AC5B49EA8F8,
        GROUP_NAME,
        "count_rust_ng_if_show_hide_82406ac5b49ea8f8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_82406ac5b49ea8f8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_82406ac5b49ea8f8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_82406ac5b49ea8f8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_82406ac5b49ea8f8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_82406ac5b49ea8f8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_82406ac5b49ea8f8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_82406ac5b49ea8f8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_82406ac5b49ea8f8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_82406ac5b49ea8f8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_82406ac5b49ea8f8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_82406ac5b49ea8f8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_82406ac5b49ea8f8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_82406ac5b49ea8f8)]
    fn reference_82406ac5b49ea8f8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_82406ac5b49ea8f8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b38f839b4410ed9c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B38F839B4410ED9C,
        GROUP_NAME,
        "count_rust_is_a_z_visible_b38f839b4410ed9c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b38f839b4410ed9c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b38f839b4410ed9c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b38f839b4410ed9c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b38f839b4410ed9c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b38f839b4410ed9c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b38f839b4410ed9c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b38f839b4410ed9c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b38f839b4410ed9c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b38f839b4410ed9c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b38f839b4410ed9c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b38f839b4410ed9c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b38f839b4410ed9c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b38f839b4410ed9c)]
    fn rust_b38f839b4410ed9c(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b38f839b4410ed9c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b38f839b4410ed9c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B38F839B4410ED9C,
        GROUP_NAME,
        "count_rust_is_a_z_visible_b38f839b4410ed9c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b38f839b4410ed9c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b38f839b4410ed9c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b38f839b4410ed9c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b38f839b4410ed9c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b38f839b4410ed9c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b38f839b4410ed9c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b38f839b4410ed9c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b38f839b4410ed9c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b38f839b4410ed9c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b38f839b4410ed9c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b38f839b4410ed9c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b38f839b4410ed9c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b38f839b4410ed9c)]
    fn reference_b38f839b4410ed9c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b38f839b4410ed9c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0598679b571fb392(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0598679B571FB392,
        GROUP_NAME,
        "count_rust_a_z_a_z0_0598679b571fb392"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0598679b571fb392)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0598679b571fb392)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0598679b571fb392)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0598679b571fb392)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0598679b571fb392)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0598679b571fb392)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0598679b571fb392)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0598679b571fb392)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0598679b571fb392)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0598679b571fb392)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0598679b571fb392)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0598679b571fb392)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0598679b571fb392)]
    fn rust_0598679b571fb392(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0598679b571fb392"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0598679b571fb392(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0598679B571FB392,
        GROUP_NAME,
        "count_rust_a_z_a_z0_0598679b571fb392"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0598679b571fb392)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0598679b571fb392)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0598679b571fb392)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0598679b571fb392)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0598679b571fb392)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0598679b571fb392)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0598679b571fb392)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0598679b571fb392)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0598679b571fb392)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0598679b571fb392)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0598679b571fb392)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0598679b571fb392)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0598679b571fb392)]
    fn reference_0598679b571fb392(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0598679b571fb392"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_44dc762396aed4d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_44DC762396AED4D5,
        GROUP_NAME,
        "count_rust_a_za_z_0_44dc762396aed4d5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_44dc762396aed4d5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_44dc762396aed4d5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_44dc762396aed4d5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_44dc762396aed4d5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_44dc762396aed4d5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_44dc762396aed4d5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_44dc762396aed4d5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_44dc762396aed4d5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_44dc762396aed4d5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_44dc762396aed4d5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_44dc762396aed4d5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_44dc762396aed4d5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_44dc762396aed4d5)]
    fn rust_44dc762396aed4d5(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_44dc762396aed4d5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_44dc762396aed4d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_44DC762396AED4D5,
        GROUP_NAME,
        "count_rust_a_za_z_0_44dc762396aed4d5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_44dc762396aed4d5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_44dc762396aed4d5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_44dc762396aed4d5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_44dc762396aed4d5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_44dc762396aed4d5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_44dc762396aed4d5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_44dc762396aed4d5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_44dc762396aed4d5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_44dc762396aed4d5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_44dc762396aed4d5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_44dc762396aed4d5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_44dc762396aed4d5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_44dc762396aed4d5)]
    fn reference_44dc762396aed4d5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_44dc762396aed4d5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9692bf21faff0683(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9692BF21FAFF0683,
        GROUP_NAME,
        "count_rust_a_za_z_9692bf21faff0683"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9692bf21faff0683)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9692bf21faff0683)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9692bf21faff0683)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9692bf21faff0683)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9692bf21faff0683)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9692bf21faff0683)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9692bf21faff0683)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9692bf21faff0683)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9692bf21faff0683)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9692bf21faff0683)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9692bf21faff0683)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9692bf21faff0683)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9692bf21faff0683)]
    fn rust_9692bf21faff0683(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9692bf21faff0683"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9692bf21faff0683(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9692BF21FAFF0683,
        GROUP_NAME,
        "count_rust_a_za_z_9692bf21faff0683"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9692bf21faff0683)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9692bf21faff0683)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9692bf21faff0683)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9692bf21faff0683)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9692bf21faff0683)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9692bf21faff0683)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9692bf21faff0683)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9692bf21faff0683)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9692bf21faff0683)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9692bf21faff0683)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9692bf21faff0683)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9692bf21faff0683)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9692bf21faff0683)]
    fn reference_9692bf21faff0683(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9692bf21faff0683"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e1335c16f25eafdf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E1335C16F25EAFDF,
        GROUP_NAME,
        "count_rust_a_za_z_statement_e1335c16f25eafdf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e1335c16f25eafdf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e1335c16f25eafdf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e1335c16f25eafdf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e1335c16f25eafdf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e1335c16f25eafdf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e1335c16f25eafdf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e1335c16f25eafdf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e1335c16f25eafdf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e1335c16f25eafdf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e1335c16f25eafdf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e1335c16f25eafdf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e1335c16f25eafdf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e1335c16f25eafdf)]
    fn rust_e1335c16f25eafdf(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e1335c16f25eafdf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e1335c16f25eafdf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E1335C16F25EAFDF,
        GROUP_NAME,
        "count_rust_a_za_z_statement_e1335c16f25eafdf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e1335c16f25eafdf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e1335c16f25eafdf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e1335c16f25eafdf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e1335c16f25eafdf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e1335c16f25eafdf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e1335c16f25eafdf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e1335c16f25eafdf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e1335c16f25eafdf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e1335c16f25eafdf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e1335c16f25eafdf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e1335c16f25eafdf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e1335c16f25eafdf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e1335c16f25eafdf)]
    fn reference_e1335c16f25eafdf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e1335c16f25eafdf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_925f77f607da1017(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_925F77F607DA1017,
        GROUP_NAME,
        "count_rust_do_while_for_in_925f77f607da1017"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_925f77f607da1017)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_925f77f607da1017)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_925f77f607da1017)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_925f77f607da1017)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_925f77f607da1017)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_925f77f607da1017)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_925f77f607da1017)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_925f77f607da1017)]
    #[bench::space_run(args = (8usize), setup = setup_rust_925f77f607da1017)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_925f77f607da1017)]
    #[bench::alternating(args = (10usize), setup = setup_rust_925f77f607da1017)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_925f77f607da1017)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_925f77f607da1017)]
    fn rust_925f77f607da1017(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_925f77f607da1017"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_925f77f607da1017(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_925F77F607DA1017,
        GROUP_NAME,
        "count_rust_do_while_for_in_925f77f607da1017"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_925f77f607da1017)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_925f77f607da1017)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_925f77f607da1017)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_925f77f607da1017)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_925f77f607da1017)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_925f77f607da1017)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_925f77f607da1017)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_925f77f607da1017)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_925f77f607da1017)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_925f77f607da1017)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_925f77f607da1017)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_925f77f607da1017)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_925f77f607da1017)]
    fn reference_925f77f607da1017(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_925f77f607da1017"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_86c52d907dd745bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_86C52D907DD745BF,
        GROUP_NAME,
        "count_rust_git_ssh_https_file_86c52d907dd745bf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_86c52d907dd745bf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_86c52d907dd745bf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_86c52d907dd745bf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_86c52d907dd745bf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_86c52d907dd745bf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_86c52d907dd745bf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_86c52d907dd745bf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_86c52d907dd745bf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_86c52d907dd745bf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_86c52d907dd745bf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_86c52d907dd745bf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_86c52d907dd745bf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_86c52d907dd745bf)]
    fn rust_86c52d907dd745bf(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_86c52d907dd745bf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_86c52d907dd745bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_86C52D907DD745BF,
        GROUP_NAME,
        "count_rust_git_ssh_https_file_86c52d907dd745bf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_86c52d907dd745bf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_86c52d907dd745bf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_86c52d907dd745bf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_86c52d907dd745bf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_86c52d907dd745bf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_86c52d907dd745bf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_86c52d907dd745bf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_86c52d907dd745bf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_86c52d907dd745bf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_86c52d907dd745bf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_86c52d907dd745bf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_86c52d907dd745bf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_86c52d907dd745bf)]
    fn reference_86c52d907dd745bf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_86c52d907dd745bf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8cc6600fc31d673f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8CC6600FC31D673F,
        GROUP_NAME,
        "count_rust_git_ssh_https_file_8cc6600fc31d673f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8cc6600fc31d673f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8cc6600fc31d673f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8cc6600fc31d673f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8cc6600fc31d673f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8cc6600fc31d673f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8cc6600fc31d673f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8cc6600fc31d673f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8cc6600fc31d673f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8cc6600fc31d673f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8cc6600fc31d673f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8cc6600fc31d673f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8cc6600fc31d673f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8cc6600fc31d673f)]
    fn rust_8cc6600fc31d673f(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8cc6600fc31d673f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8cc6600fc31d673f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8CC6600FC31D673F,
        GROUP_NAME,
        "count_rust_git_ssh_https_file_8cc6600fc31d673f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8cc6600fc31d673f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8cc6600fc31d673f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8cc6600fc31d673f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8cc6600fc31d673f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8cc6600fc31d673f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8cc6600fc31d673f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8cc6600fc31d673f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8cc6600fc31d673f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8cc6600fc31d673f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8cc6600fc31d673f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8cc6600fc31d673f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8cc6600fc31d673f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8cc6600fc31d673f)]
    fn reference_8cc6600fc31d673f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8cc6600fc31d673f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e682f4760e0d2b79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E682F4760E0D2B79,
        GROUP_NAME,
        "count_rust_blockstatement_switchstateme_e682f4760e0d2b79"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e682f4760e0d2b79)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e682f4760e0d2b79)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e682f4760e0d2b79)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e682f4760e0d2b79)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e682f4760e0d2b79)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e682f4760e0d2b79)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e682f4760e0d2b79)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e682f4760e0d2b79)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e682f4760e0d2b79)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e682f4760e0d2b79)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e682f4760e0d2b79)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e682f4760e0d2b79)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e682f4760e0d2b79)]
    fn rust_e682f4760e0d2b79(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e682f4760e0d2b79"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e682f4760e0d2b79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E682F4760E0D2B79,
        GROUP_NAME,
        "count_rust_blockstatement_switchstateme_e682f4760e0d2b79"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e682f4760e0d2b79)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e682f4760e0d2b79)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e682f4760e0d2b79)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e682f4760e0d2b79)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e682f4760e0d2b79)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e682f4760e0d2b79)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e682f4760e0d2b79)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e682f4760e0d2b79)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e682f4760e0d2b79)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e682f4760e0d2b79)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e682f4760e0d2b79)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e682f4760e0d2b79)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e682f4760e0d2b79)]
    fn reference_e682f4760e0d2b79(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e682f4760e0d2b79"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2f763391effb9137(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2F763391EFFB9137,
        GROUP_NAME,
        "count_rust_pattern_2f763391effb9137"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2f763391effb9137)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2f763391effb9137)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2f763391effb9137)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2f763391effb9137)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2f763391effb9137)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2f763391effb9137)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2f763391effb9137)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2f763391effb9137)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2f763391effb9137)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2f763391effb9137)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2f763391effb9137)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2f763391effb9137)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2f763391effb9137)]
    fn rust_2f763391effb9137(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2f763391effb9137"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2f763391effb9137(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2F763391EFFB9137,
        GROUP_NAME,
        "count_rust_pattern_2f763391effb9137"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2f763391effb9137)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2f763391effb9137)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2f763391effb9137)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2f763391effb9137)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2f763391effb9137)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2f763391effb9137)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2f763391effb9137)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2f763391effb9137)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2f763391effb9137)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2f763391effb9137)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2f763391effb9137)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2f763391effb9137)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2f763391effb9137)]
    fn reference_2f763391effb9137(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2f763391effb9137"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e938cf438c239225(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E938CF438C239225,
        GROUP_NAME,
        "count_rust_eslint_globals_exported_e938cf438c239225"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e938cf438c239225)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e938cf438c239225)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e938cf438c239225)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e938cf438c239225)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e938cf438c239225)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e938cf438c239225)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e938cf438c239225)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e938cf438c239225)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e938cf438c239225)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e938cf438c239225)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e938cf438c239225)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e938cf438c239225)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e938cf438c239225)]
    fn rust_e938cf438c239225(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e938cf438c239225"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e938cf438c239225(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E938CF438C239225,
        GROUP_NAME,
        "count_rust_eslint_globals_exported_e938cf438c239225"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e938cf438c239225)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e938cf438c239225)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e938cf438c239225)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e938cf438c239225)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e938cf438c239225)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e938cf438c239225)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e938cf438c239225)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e938cf438c239225)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e938cf438c239225)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e938cf438c239225)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e938cf438c239225)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e938cf438c239225)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e938cf438c239225)]
    fn reference_e938cf438c239225(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e938cf438c239225"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2f1d3418cbdc0fc2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2F1D3418CBDC0FC2,
        GROUP_NAME,
        "count_rust_is_a_z_id_2f1d3418cbdc0fc2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2f1d3418cbdc0fc2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2f1d3418cbdc0fc2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2f1d3418cbdc0fc2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2f1d3418cbdc0fc2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2f1d3418cbdc0fc2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2f1d3418cbdc0fc2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2f1d3418cbdc0fc2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2f1d3418cbdc0fc2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2f1d3418cbdc0fc2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2f1d3418cbdc0fc2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2f1d3418cbdc0fc2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2f1d3418cbdc0fc2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2f1d3418cbdc0fc2)]
    fn rust_2f1d3418cbdc0fc2(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2f1d3418cbdc0fc2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2f1d3418cbdc0fc2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2F1D3418CBDC0FC2,
        GROUP_NAME,
        "count_rust_is_a_z_id_2f1d3418cbdc0fc2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2f1d3418cbdc0fc2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2f1d3418cbdc0fc2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2f1d3418cbdc0fc2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2f1d3418cbdc0fc2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2f1d3418cbdc0fc2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2f1d3418cbdc0fc2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2f1d3418cbdc0fc2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2f1d3418cbdc0fc2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2f1d3418cbdc0fc2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2f1d3418cbdc0fc2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2f1d3418cbdc0fc2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2f1d3418cbdc0fc2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2f1d3418cbdc0fc2)]
    fn reference_2f1d3418cbdc0fc2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2f1d3418cbdc0fc2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f33ca0939be21ce4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F33CA0939BE21CE4, GROUP_NAME, "count_rust_a_z_f33ca0939be21ce4")]
    #[bench::empty(args = (0usize), setup = setup_rust_f33ca0939be21ce4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f33ca0939be21ce4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f33ca0939be21ce4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f33ca0939be21ce4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f33ca0939be21ce4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f33ca0939be21ce4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f33ca0939be21ce4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f33ca0939be21ce4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f33ca0939be21ce4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f33ca0939be21ce4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f33ca0939be21ce4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f33ca0939be21ce4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f33ca0939be21ce4)]
    fn rust_f33ca0939be21ce4(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f33ca0939be21ce4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f33ca0939be21ce4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F33CA0939BE21CE4,
        GROUP_NAME,
        "count_rust_a_z_f33ca0939be21ce4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f33ca0939be21ce4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f33ca0939be21ce4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f33ca0939be21ce4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f33ca0939be21ce4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f33ca0939be21ce4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f33ca0939be21ce4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f33ca0939be21ce4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f33ca0939be21ce4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f33ca0939be21ce4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f33ca0939be21ce4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f33ca0939be21ce4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f33ca0939be21ce4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f33ca0939be21ce4)]
    fn reference_f33ca0939be21ce4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f33ca0939be21ce4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_04fb95527461584c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_04FB95527461584C,
        GROUP_NAME,
        "count_rust_a_za_z_04fb95527461584c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_04fb95527461584c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_04fb95527461584c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_04fb95527461584c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_04fb95527461584c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_04fb95527461584c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_04fb95527461584c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_04fb95527461584c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_04fb95527461584c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_04fb95527461584c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_04fb95527461584c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_04fb95527461584c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_04fb95527461584c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_04fb95527461584c)]
    fn rust_04fb95527461584c(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_04fb95527461584c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_04fb95527461584c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_04FB95527461584C,
        GROUP_NAME,
        "count_rust_a_za_z_04fb95527461584c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_04fb95527461584c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_04fb95527461584c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_04fb95527461584c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_04fb95527461584c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_04fb95527461584c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_04fb95527461584c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_04fb95527461584c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_04fb95527461584c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_04fb95527461584c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_04fb95527461584c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_04fb95527461584c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_04fb95527461584c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_04fb95527461584c)]
    fn reference_04fb95527461584c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_04fb95527461584c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5fe64bfba32d5c6b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5FE64BFBA32D5C6B,
        GROUP_NAME,
        "count_rust_border_top_right_bottom_5fe64bfba32d5c6b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5fe64bfba32d5c6b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5fe64bfba32d5c6b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5fe64bfba32d5c6b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5fe64bfba32d5c6b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5fe64bfba32d5c6b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5fe64bfba32d5c6b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5fe64bfba32d5c6b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5fe64bfba32d5c6b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5fe64bfba32d5c6b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5fe64bfba32d5c6b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5fe64bfba32d5c6b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5fe64bfba32d5c6b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5fe64bfba32d5c6b)]
    fn rust_5fe64bfba32d5c6b(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5fe64bfba32d5c6b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5fe64bfba32d5c6b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5FE64BFBA32D5C6B,
        GROUP_NAME,
        "count_rust_border_top_right_bottom_5fe64bfba32d5c6b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5fe64bfba32d5c6b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5fe64bfba32d5c6b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5fe64bfba32d5c6b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5fe64bfba32d5c6b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5fe64bfba32d5c6b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5fe64bfba32d5c6b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5fe64bfba32d5c6b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5fe64bfba32d5c6b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5fe64bfba32d5c6b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5fe64bfba32d5c6b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5fe64bfba32d5c6b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5fe64bfba32d5c6b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5fe64bfba32d5c6b)]
    fn reference_5fe64bfba32d5c6b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5fe64bfba32d5c6b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_12a850f307804e13(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_12A850F307804E13,
        GROUP_NAME,
        "count_rust_prefers_color_scheme_reduced_12a850f307804e13"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_12a850f307804e13)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_12a850f307804e13)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_12a850f307804e13)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_12a850f307804e13)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_12a850f307804e13)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_12a850f307804e13)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_12a850f307804e13)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_12a850f307804e13)]
    #[bench::space_run(args = (8usize), setup = setup_rust_12a850f307804e13)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_12a850f307804e13)]
    #[bench::alternating(args = (10usize), setup = setup_rust_12a850f307804e13)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_12a850f307804e13)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_12a850f307804e13)]
    fn rust_12a850f307804e13(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_12a850f307804e13"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_12a850f307804e13(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_12A850F307804E13,
        GROUP_NAME,
        "count_rust_prefers_color_scheme_reduced_12a850f307804e13"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_12a850f307804e13)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_12a850f307804e13)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_12a850f307804e13)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_12a850f307804e13)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_12a850f307804e13)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_12a850f307804e13)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_12a850f307804e13)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_12a850f307804e13)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_12a850f307804e13)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_12a850f307804e13)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_12a850f307804e13)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_12a850f307804e13)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_12a850f307804e13)]
    fn reference_12a850f307804e13(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_12a850f307804e13"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_78a3a226f86e6c5b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_78A3A226F86E6C5B,
        GROUP_NAME,
        "count_rust_set_interval_timeout_execscr_78a3a226f86e6c5b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_78a3a226f86e6c5b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_78a3a226f86e6c5b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_78a3a226f86e6c5b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_78a3a226f86e6c5b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_78a3a226f86e6c5b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_78a3a226f86e6c5b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_78a3a226f86e6c5b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_78a3a226f86e6c5b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_78a3a226f86e6c5b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_78a3a226f86e6c5b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_78a3a226f86e6c5b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_78a3a226f86e6c5b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_78a3a226f86e6c5b)]
    fn rust_78a3a226f86e6c5b(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_78a3a226f86e6c5b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_78a3a226f86e6c5b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_78A3A226F86E6C5B,
        GROUP_NAME,
        "count_rust_set_interval_timeout_execscr_78a3a226f86e6c5b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_78a3a226f86e6c5b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_78a3a226f86e6c5b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_78a3a226f86e6c5b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_78a3a226f86e6c5b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_78a3a226f86e6c5b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_78a3a226f86e6c5b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_78a3a226f86e6c5b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_78a3a226f86e6c5b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_78a3a226f86e6c5b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_78a3a226f86e6c5b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_78a3a226f86e6c5b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_78a3a226f86e6c5b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_78a3a226f86e6c5b)]
    fn reference_78a3a226f86e6c5b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_78a3a226f86e6c5b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7af18655638efbea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7AF18655638EFBEA,
        GROUP_NAME,
        "count_rust_function_declaration_express_7af18655638efbea"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7af18655638efbea)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7af18655638efbea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7af18655638efbea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7af18655638efbea)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7af18655638efbea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7af18655638efbea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7af18655638efbea)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7af18655638efbea)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7af18655638efbea)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7af18655638efbea)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7af18655638efbea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7af18655638efbea)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7af18655638efbea)]
    fn rust_7af18655638efbea(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7af18655638efbea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7af18655638efbea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7AF18655638EFBEA,
        GROUP_NAME,
        "count_rust_function_declaration_express_7af18655638efbea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7af18655638efbea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7af18655638efbea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7af18655638efbea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7af18655638efbea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7af18655638efbea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7af18655638efbea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7af18655638efbea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7af18655638efbea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7af18655638efbea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7af18655638efbea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7af18655638efbea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7af18655638efbea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7af18655638efbea)]
    fn reference_7af18655638efbea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7af18655638efbea"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9cadced14e3370d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9CADCED14E3370D6,
        GROUP_NAME,
        "count_rust_define_delete_property_set_9cadced14e3370d6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9cadced14e3370d6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9cadced14e3370d6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9cadced14e3370d6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9cadced14e3370d6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9cadced14e3370d6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9cadced14e3370d6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9cadced14e3370d6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9cadced14e3370d6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9cadced14e3370d6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9cadced14e3370d6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9cadced14e3370d6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9cadced14e3370d6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9cadced14e3370d6)]
    fn rust_9cadced14e3370d6(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9cadced14e3370d6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9cadced14e3370d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9CADCED14E3370D6,
        GROUP_NAME,
        "count_rust_define_delete_property_set_9cadced14e3370d6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9cadced14e3370d6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9cadced14e3370d6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9cadced14e3370d6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9cadced14e3370d6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9cadced14e3370d6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9cadced14e3370d6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9cadced14e3370d6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9cadced14e3370d6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9cadced14e3370d6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9cadced14e3370d6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9cadced14e3370d6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9cadced14e3370d6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9cadced14e3370d6)]
    fn reference_9cadced14e3370d6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9cadced14e3370d6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_804583d1d668dfb2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_804583D1D668DFB2,
        GROUP_NAME,
        "count_rust_function_class_declaration_e_804583d1d668dfb2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_804583d1d668dfb2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_804583d1d668dfb2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_804583d1d668dfb2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_804583d1d668dfb2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_804583d1d668dfb2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_804583d1d668dfb2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_804583d1d668dfb2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_804583d1d668dfb2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_804583d1d668dfb2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_804583d1d668dfb2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_804583d1d668dfb2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_804583d1d668dfb2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_804583d1d668dfb2)]
    fn rust_804583d1d668dfb2(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_804583d1d668dfb2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_804583d1d668dfb2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_804583D1D668DFB2,
        GROUP_NAME,
        "count_rust_function_class_declaration_e_804583d1d668dfb2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_804583d1d668dfb2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_804583d1d668dfb2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_804583d1d668dfb2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_804583d1d668dfb2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_804583d1d668dfb2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_804583d1d668dfb2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_804583d1d668dfb2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_804583d1d668dfb2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_804583d1d668dfb2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_804583d1d668dfb2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_804583d1d668dfb2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_804583d1d668dfb2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_804583d1d668dfb2)]
    fn reference_804583d1d668dfb2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_804583d1d668dfb2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_904d30ca44947c90(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_904D30CA44947C90,
        GROUP_NAME,
        "count_rust_dowhile_for_forin_forof_904d30ca44947c90"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_904d30ca44947c90)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_904d30ca44947c90)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_904d30ca44947c90)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_904d30ca44947c90)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_904d30ca44947c90)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_904d30ca44947c90)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_904d30ca44947c90)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_904d30ca44947c90)]
    #[bench::space_run(args = (8usize), setup = setup_rust_904d30ca44947c90)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_904d30ca44947c90)]
    #[bench::alternating(args = (10usize), setup = setup_rust_904d30ca44947c90)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_904d30ca44947c90)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_904d30ca44947c90)]
    fn rust_904d30ca44947c90(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_904d30ca44947c90"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_904d30ca44947c90(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_904D30CA44947C90,
        GROUP_NAME,
        "count_rust_dowhile_for_forin_forof_904d30ca44947c90"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_904d30ca44947c90)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_904d30ca44947c90)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_904d30ca44947c90)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_904d30ca44947c90)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_904d30ca44947c90)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_904d30ca44947c90)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_904d30ca44947c90)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_904d30ca44947c90)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_904d30ca44947c90)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_904d30ca44947c90)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_904d30ca44947c90)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_904d30ca44947c90)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_904d30ca44947c90)]
    fn reference_904d30ca44947c90(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_904d30ca44947c90"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_99e653379310c6fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_99E653379310C6FA,
        GROUP_NAME,
        "count_rust_pattern_99e653379310c6fa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_99e653379310c6fa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_99e653379310c6fa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_99e653379310c6fa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_99e653379310c6fa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_99e653379310c6fa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_99e653379310c6fa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_99e653379310c6fa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_99e653379310c6fa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_99e653379310c6fa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_99e653379310c6fa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_99e653379310c6fa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_99e653379310c6fa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_99e653379310c6fa)]
    fn rust_99e653379310c6fa(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_99e653379310c6fa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_99e653379310c6fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_99E653379310C6FA,
        GROUP_NAME,
        "count_rust_pattern_99e653379310c6fa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_99e653379310c6fa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_99e653379310c6fa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_99e653379310c6fa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_99e653379310c6fa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_99e653379310c6fa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_99e653379310c6fa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_99e653379310c6fa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_99e653379310c6fa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_99e653379310c6fa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_99e653379310c6fa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_99e653379310c6fa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_99e653379310c6fa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_99e653379310c6fa)]
    fn reference_99e653379310c6fa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_99e653379310c6fa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_204cf5e9529d6f6c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_204CF5E9529D6F6C,
        GROUP_NAME,
        "count_rust_pattern_204cf5e9529d6f6c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_204cf5e9529d6f6c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_204cf5e9529d6f6c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_204cf5e9529d6f6c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_204cf5e9529d6f6c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_204cf5e9529d6f6c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_204cf5e9529d6f6c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_204cf5e9529d6f6c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_204cf5e9529d6f6c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_204cf5e9529d6f6c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_204cf5e9529d6f6c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_204cf5e9529d6f6c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_204cf5e9529d6f6c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_204cf5e9529d6f6c)]
    fn rust_204cf5e9529d6f6c(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_204cf5e9529d6f6c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_204cf5e9529d6f6c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_204CF5E9529D6F6C,
        GROUP_NAME,
        "count_rust_pattern_204cf5e9529d6f6c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_204cf5e9529d6f6c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_204cf5e9529d6f6c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_204cf5e9529d6f6c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_204cf5e9529d6f6c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_204cf5e9529d6f6c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_204cf5e9529d6f6c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_204cf5e9529d6f6c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_204cf5e9529d6f6c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_204cf5e9529d6f6c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_204cf5e9529d6f6c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_204cf5e9529d6f6c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_204cf5e9529d6f6c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_204cf5e9529d6f6c)]
    fn reference_204cf5e9529d6f6c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_204cf5e9529d6f6c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_31e2ff51cc9740fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_31E2FF51CC9740FB, GROUP_NAME, "count_rust_a_z_31e2ff51cc9740fb")]
    #[bench::empty(args = (0usize), setup = setup_rust_31e2ff51cc9740fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_31e2ff51cc9740fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_31e2ff51cc9740fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_31e2ff51cc9740fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_31e2ff51cc9740fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_31e2ff51cc9740fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_31e2ff51cc9740fb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_31e2ff51cc9740fb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_31e2ff51cc9740fb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_31e2ff51cc9740fb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_31e2ff51cc9740fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_31e2ff51cc9740fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_31e2ff51cc9740fb)]
    fn rust_31e2ff51cc9740fb(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_31e2ff51cc9740fb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_31e2ff51cc9740fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_31E2FF51CC9740FB,
        GROUP_NAME,
        "count_rust_a_z_31e2ff51cc9740fb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_31e2ff51cc9740fb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_31e2ff51cc9740fb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_31e2ff51cc9740fb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_31e2ff51cc9740fb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_31e2ff51cc9740fb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_31e2ff51cc9740fb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_31e2ff51cc9740fb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_31e2ff51cc9740fb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_31e2ff51cc9740fb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_31e2ff51cc9740fb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_31e2ff51cc9740fb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_31e2ff51cc9740fb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_31e2ff51cc9740fb)]
    fn reference_31e2ff51cc9740fb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_31e2ff51cc9740fb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f2e1c11247369535(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F2E1C11247369535, GROUP_NAME, "count_rust_a_z_f2e1c11247369535")]
    #[bench::empty(args = (0usize), setup = setup_rust_f2e1c11247369535)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f2e1c11247369535)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f2e1c11247369535)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f2e1c11247369535)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f2e1c11247369535)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f2e1c11247369535)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f2e1c11247369535)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f2e1c11247369535)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f2e1c11247369535)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f2e1c11247369535)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f2e1c11247369535)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f2e1c11247369535)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f2e1c11247369535)]
    fn rust_f2e1c11247369535(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f2e1c11247369535"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f2e1c11247369535(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F2E1C11247369535,
        GROUP_NAME,
        "count_rust_a_z_f2e1c11247369535"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f2e1c11247369535)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f2e1c11247369535)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f2e1c11247369535)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f2e1c11247369535)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f2e1c11247369535)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f2e1c11247369535)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f2e1c11247369535)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f2e1c11247369535)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f2e1c11247369535)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f2e1c11247369535)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f2e1c11247369535)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f2e1c11247369535)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f2e1c11247369535)]
    fn reference_f2e1c11247369535(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f2e1c11247369535"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4e4e9e46128dd587(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_4E4E9E46128DD587, GROUP_NAME, "count_rust_a_z_4e4e9e46128dd587")]
    #[bench::empty(args = (0usize), setup = setup_rust_4e4e9e46128dd587)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4e4e9e46128dd587)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4e4e9e46128dd587)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4e4e9e46128dd587)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4e4e9e46128dd587)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4e4e9e46128dd587)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4e4e9e46128dd587)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4e4e9e46128dd587)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4e4e9e46128dd587)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4e4e9e46128dd587)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4e4e9e46128dd587)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4e4e9e46128dd587)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4e4e9e46128dd587)]
    fn rust_4e4e9e46128dd587(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4e4e9e46128dd587"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4e4e9e46128dd587(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4E4E9E46128DD587,
        GROUP_NAME,
        "count_rust_a_z_4e4e9e46128dd587"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4e4e9e46128dd587)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4e4e9e46128dd587)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4e4e9e46128dd587)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4e4e9e46128dd587)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4e4e9e46128dd587)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4e4e9e46128dd587)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4e4e9e46128dd587)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4e4e9e46128dd587)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4e4e9e46128dd587)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4e4e9e46128dd587)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4e4e9e46128dd587)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4e4e9e46128dd587)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4e4e9e46128dd587)]
    fn reference_4e4e9e46128dd587(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4e4e9e46128dd587"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6851a8e78cd63dcf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6851A8E78CD63DCF, GROUP_NAME, "count_rust_a_z_6851a8e78cd63dcf")]
    #[bench::empty(args = (0usize), setup = setup_rust_6851a8e78cd63dcf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6851a8e78cd63dcf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6851a8e78cd63dcf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6851a8e78cd63dcf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6851a8e78cd63dcf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6851a8e78cd63dcf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6851a8e78cd63dcf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6851a8e78cd63dcf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6851a8e78cd63dcf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6851a8e78cd63dcf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6851a8e78cd63dcf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6851a8e78cd63dcf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6851a8e78cd63dcf)]
    fn rust_6851a8e78cd63dcf(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6851a8e78cd63dcf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6851a8e78cd63dcf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6851A8E78CD63DCF,
        GROUP_NAME,
        "count_rust_a_z_6851a8e78cd63dcf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6851a8e78cd63dcf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6851a8e78cd63dcf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6851a8e78cd63dcf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6851a8e78cd63dcf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6851a8e78cd63dcf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6851a8e78cd63dcf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6851a8e78cd63dcf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6851a8e78cd63dcf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6851a8e78cd63dcf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6851a8e78cd63dcf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6851a8e78cd63dcf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6851a8e78cd63dcf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6851a8e78cd63dcf)]
    fn reference_6851a8e78cd63dcf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6851a8e78cd63dcf"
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
                criterion::BenchmarkId::new(RUST_6743832097875D73.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6743832097875d73(regime);
                    bencher.iter(|| rust_6743832097875d73(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6743832097875D73.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6743832097875d73(regime);
                    bencher.iter(|| reference_6743832097875d73(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B6A37252474CCBE1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b6a37252474ccbe1(regime);
                    bencher.iter(|| rust_b6a37252474ccbe1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B6A37252474CCBE1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b6a37252474ccbe1(regime);
                    bencher.iter(|| reference_b6a37252474ccbe1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A2A97970CDA009FF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a2a97970cda009ff(regime);
                    bencher.iter(|| rust_a2a97970cda009ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A2A97970CDA009FF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a2a97970cda009ff(regime);
                    bencher.iter(|| reference_a2a97970cda009ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8E18A5BD4E8B636D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8e18a5bd4e8b636d(regime);
                    bencher.iter(|| rust_8e18a5bd4e8b636d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8E18A5BD4E8B636D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8e18a5bd4e8b636d(regime);
                    bencher.iter(|| reference_8e18a5bd4e8b636d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_82406AC5B49EA8F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_82406ac5b49ea8f8(regime);
                    bencher.iter(|| rust_82406ac5b49ea8f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_82406AC5B49EA8F8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_82406ac5b49ea8f8(regime);
                    bencher.iter(|| reference_82406ac5b49ea8f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B38F839B4410ED9C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b38f839b4410ed9c(regime);
                    bencher.iter(|| rust_b38f839b4410ed9c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B38F839B4410ED9C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b38f839b4410ed9c(regime);
                    bencher.iter(|| reference_b38f839b4410ed9c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0598679B571FB392.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0598679b571fb392(regime);
                    bencher.iter(|| rust_0598679b571fb392(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0598679B571FB392.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0598679b571fb392(regime);
                    bencher.iter(|| reference_0598679b571fb392(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_44DC762396AED4D5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_44dc762396aed4d5(regime);
                    bencher.iter(|| rust_44dc762396aed4d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_44DC762396AED4D5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_44dc762396aed4d5(regime);
                    bencher.iter(|| reference_44dc762396aed4d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9692BF21FAFF0683.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9692bf21faff0683(regime);
                    bencher.iter(|| rust_9692bf21faff0683(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9692BF21FAFF0683.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9692bf21faff0683(regime);
                    bencher.iter(|| reference_9692bf21faff0683(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E1335C16F25EAFDF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e1335c16f25eafdf(regime);
                    bencher.iter(|| rust_e1335c16f25eafdf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E1335C16F25EAFDF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e1335c16f25eafdf(regime);
                    bencher.iter(|| reference_e1335c16f25eafdf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_925F77F607DA1017.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_925f77f607da1017(regime);
                    bencher.iter(|| rust_925f77f607da1017(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_925F77F607DA1017.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_925f77f607da1017(regime);
                    bencher.iter(|| reference_925f77f607da1017(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_86C52D907DD745BF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_86c52d907dd745bf(regime);
                    bencher.iter(|| rust_86c52d907dd745bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_86C52D907DD745BF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_86c52d907dd745bf(regime);
                    bencher.iter(|| reference_86c52d907dd745bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8CC6600FC31D673F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8cc6600fc31d673f(regime);
                    bencher.iter(|| rust_8cc6600fc31d673f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8CC6600FC31D673F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8cc6600fc31d673f(regime);
                    bencher.iter(|| reference_8cc6600fc31d673f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E682F4760E0D2B79.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e682f4760e0d2b79(regime);
                    bencher.iter(|| rust_e682f4760e0d2b79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E682F4760E0D2B79.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e682f4760e0d2b79(regime);
                    bencher.iter(|| reference_e682f4760e0d2b79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2F763391EFFB9137.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2f763391effb9137(regime);
                    bencher.iter(|| rust_2f763391effb9137(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2F763391EFFB9137.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2f763391effb9137(regime);
                    bencher.iter(|| reference_2f763391effb9137(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E938CF438C239225.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e938cf438c239225(regime);
                    bencher.iter(|| rust_e938cf438c239225(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E938CF438C239225.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e938cf438c239225(regime);
                    bencher.iter(|| reference_e938cf438c239225(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2F1D3418CBDC0FC2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2f1d3418cbdc0fc2(regime);
                    bencher.iter(|| rust_2f1d3418cbdc0fc2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2F1D3418CBDC0FC2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2f1d3418cbdc0fc2(regime);
                    bencher.iter(|| reference_2f1d3418cbdc0fc2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F33CA0939BE21CE4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f33ca0939be21ce4(regime);
                    bencher.iter(|| rust_f33ca0939be21ce4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F33CA0939BE21CE4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f33ca0939be21ce4(regime);
                    bencher.iter(|| reference_f33ca0939be21ce4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_04FB95527461584C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_04fb95527461584c(regime);
                    bencher.iter(|| rust_04fb95527461584c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_04FB95527461584C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_04fb95527461584c(regime);
                    bencher.iter(|| reference_04fb95527461584c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5FE64BFBA32D5C6B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5fe64bfba32d5c6b(regime);
                    bencher.iter(|| rust_5fe64bfba32d5c6b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5FE64BFBA32D5C6B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5fe64bfba32d5c6b(regime);
                    bencher.iter(|| reference_5fe64bfba32d5c6b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_12A850F307804E13.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_12a850f307804e13(regime);
                    bencher.iter(|| rust_12a850f307804e13(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_12A850F307804E13.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_12a850f307804e13(regime);
                    bencher.iter(|| reference_12a850f307804e13(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_78A3A226F86E6C5B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_78a3a226f86e6c5b(regime);
                    bencher.iter(|| rust_78a3a226f86e6c5b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_78A3A226F86E6C5B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_78a3a226f86e6c5b(regime);
                    bencher.iter(|| reference_78a3a226f86e6c5b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7AF18655638EFBEA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7af18655638efbea(regime);
                    bencher.iter(|| rust_7af18655638efbea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7AF18655638EFBEA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7af18655638efbea(regime);
                    bencher.iter(|| reference_7af18655638efbea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9CADCED14E3370D6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9cadced14e3370d6(regime);
                    bencher.iter(|| rust_9cadced14e3370d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9CADCED14E3370D6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9cadced14e3370d6(regime);
                    bencher.iter(|| reference_9cadced14e3370d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_804583D1D668DFB2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_804583d1d668dfb2(regime);
                    bencher.iter(|| rust_804583d1d668dfb2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_804583D1D668DFB2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_804583d1d668dfb2(regime);
                    bencher.iter(|| reference_804583d1d668dfb2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_904D30CA44947C90.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_904d30ca44947c90(regime);
                    bencher.iter(|| rust_904d30ca44947c90(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_904D30CA44947C90.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_904d30ca44947c90(regime);
                    bencher.iter(|| reference_904d30ca44947c90(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_99E653379310C6FA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_99e653379310c6fa(regime);
                    bencher.iter(|| rust_99e653379310c6fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_99E653379310C6FA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_99e653379310c6fa(regime);
                    bencher.iter(|| reference_99e653379310c6fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_204CF5E9529D6F6C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_204cf5e9529d6f6c(regime);
                    bencher.iter(|| rust_204cf5e9529d6f6c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_204CF5E9529D6F6C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_204cf5e9529d6f6c(regime);
                    bencher.iter(|| reference_204cf5e9529d6f6c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_31E2FF51CC9740FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_31e2ff51cc9740fb(regime);
                    bencher.iter(|| rust_31e2ff51cc9740fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_31E2FF51CC9740FB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_31e2ff51cc9740fb(regime);
                    bencher.iter(|| reference_31e2ff51cc9740fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F2E1C11247369535.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f2e1c11247369535(regime);
                    bencher.iter(|| rust_f2e1c11247369535(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F2E1C11247369535.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f2e1c11247369535(regime);
                    bencher.iter(|| reference_f2e1c11247369535(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4E4E9E46128DD587.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4e4e9e46128dd587(regime);
                    bencher.iter(|| rust_4e4e9e46128dd587(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4E4E9E46128DD587.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4e4e9e46128dd587(regime);
                    bencher.iter(|| reference_4e4e9e46128dd587(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6851A8E78CD63DCF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6851a8e78cd63dcf(regime);
                    bencher.iter(|| rust_6851a8e78cd63dcf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6851A8E78CD63DCF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6851a8e78cd63dcf(regime);
                    bencher.iter(|| reference_6851a8e78cd63dcf(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_6743832097875D73 , REFERENCE_6743832097875D73 , RUST_B6A37252474CCBE1 , REFERENCE_B6A37252474CCBE1 , RUST_A2A97970CDA009FF , REFERENCE_A2A97970CDA009FF , RUST_8E18A5BD4E8B636D , REFERENCE_8E18A5BD4E8B636D , RUST_82406AC5B49EA8F8 , REFERENCE_82406AC5B49EA8F8 , RUST_B38F839B4410ED9C , REFERENCE_B38F839B4410ED9C , RUST_0598679B571FB392 , REFERENCE_0598679B571FB392 , RUST_44DC762396AED4D5 , REFERENCE_44DC762396AED4D5 , RUST_9692BF21FAFF0683 , REFERENCE_9692BF21FAFF0683 , RUST_E1335C16F25EAFDF , REFERENCE_E1335C16F25EAFDF , RUST_925F77F607DA1017 , REFERENCE_925F77F607DA1017 , RUST_86C52D907DD745BF , REFERENCE_86C52D907DD745BF , RUST_8CC6600FC31D673F , REFERENCE_8CC6600FC31D673F , RUST_E682F4760E0D2B79 , REFERENCE_E682F4760E0D2B79 , RUST_2F763391EFFB9137 , REFERENCE_2F763391EFFB9137 , RUST_E938CF438C239225 , REFERENCE_E938CF438C239225 , RUST_2F1D3418CBDC0FC2 , REFERENCE_2F1D3418CBDC0FC2 , RUST_F33CA0939BE21CE4 , REFERENCE_F33CA0939BE21CE4 , RUST_04FB95527461584C , REFERENCE_04FB95527461584C , RUST_5FE64BFBA32D5C6B , REFERENCE_5FE64BFBA32D5C6B , RUST_12A850F307804E13 , REFERENCE_12A850F307804E13 , RUST_78A3A226F86E6C5B , REFERENCE_78A3A226F86E6C5B , RUST_7AF18655638EFBEA , REFERENCE_7AF18655638EFBEA , RUST_9CADCED14E3370D6 , REFERENCE_9CADCED14E3370D6 , RUST_804583D1D668DFB2 , REFERENCE_804583D1D668DFB2 , RUST_904D30CA44947C90 , REFERENCE_904D30CA44947C90 , RUST_99E653379310C6FA , REFERENCE_99E653379310C6FA , RUST_204CF5E9529D6F6C , REFERENCE_204CF5E9529D6F6C , RUST_31E2FF51CC9740FB , REFERENCE_31E2FF51CC9740FB , RUST_F2E1C11247369535 , REFERENCE_F2E1C11247369535 , RUST_4E4E9E46128DD587 , REFERENCE_4E4E9E46128DD587 , RUST_6851A8E78CD63DCF , REFERENCE_6851A8E78CD63DCF] , } , } ,);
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
