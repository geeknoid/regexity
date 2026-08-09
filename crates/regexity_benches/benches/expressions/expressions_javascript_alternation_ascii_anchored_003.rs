//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_alternation_ascii_anchored_003";
regexity::regex!(Native0, "^(?:=+|-+)$", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^(?:=+|-+)$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^\\/|^[A-Z]:", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^\\/|^[A-Z]:", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^(?:\\/|[A-Z]:|\\\\\\\\)", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^(?:\\/|[A-Z]:|\\\\\\\\)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "^(?:\\/|(?:[A-Za-z]:)?[/\\\\|])",
    dialect = JavaScript
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^(?:\\/|(?:[A-Za-z]:)?[/\\\\|])", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "^(?:RestElement|(?:Experimental)?RestProperty)$",
    dialect = JavaScript
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "^(?:RestElement|(?:Experimental)?RestProperty)$",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "^text\\/|^application\\/(javascript|json)",
    dialect = JavaScript
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "^text\\/|^application\\/(javascript|json)",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^(?:data|https?):", dialect = JavaScript);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^(?:data|https?):", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^(?:\\/\\/|https?:\\/\\/|#)", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^(?:\\/\\/|https?:\\/\\/|#)", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "^(?:\\/\\/|https?:\\/\\/|std:|jsr:|npm:)",
    dialect = JavaScript
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "^(?:\\/\\/|https?:\\/\\/|std:|jsr:|npm:)",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "^(?:\\/\\/|https?:\\/\\/|#|std:|jsr:|npm:)",
    dialect = JavaScript
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "^(?:\\/\\/|https?:\\/\\/|#|std:|jsr:|npm:)",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "^(?:parents|prev(?:Until|All))",
    dialect = JavaScript
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^(?:parents|prev(?:Until|All))", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "^(?:assign|definePropert(?:y|ies)|freeze|setPrototypeOf)$",
    dialect = JavaScript
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "^(?:assign|definePropert(?:y|ies)|freeze|setPrototypeOf)$",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "^(?:Program|(?:Function|Class)(?:Declaration|Expression)|ArrowFunctionExpression)$",
    dialect = JavaScript
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "^(?:Program|(?:Function|Class)(?:Declaration|Expression)|ArrowFunctionExpression)$",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "^(?:Program|(?:Function|Class)(?:Declaration|Expression)|ArrowFunctionExpression|DoWhileStatement|WhileStatement|ForOfStatement|ForInStatement|ForStatement)$",
    dialect = JavaScript
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "^(?:Program|(?:Function|Class)(?:Declaration|Expression)|ArrowFunctionExpression|DoWhileStatement|WhileStatement|ForOfStatement|ForInStatement|ForStatement)$",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "^(?:Program|(?:Function|Class)(?:Declaration|Expression)|ArrowFunctionExpression|DoWhileStatement|WhileStatement|ForOfStatement|ForInStatement|ForStatement|SwitchStatement)$",
    dialect = JavaScript
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "^(?:Program|(?:Function|Class)(?:Declaration|Expression)|ArrowFunctionExpression|DoWhileStatement|WhileStatement|ForOfStatement|ForInStatement|ForStatement|SwitchStatement)$",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^Import|^Export", dialect = JavaScript);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^Import|^Export", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^(?:is|get)", dialect = JavaScript);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^(?:is|get)", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^\\.\\/|^\\.", dialect = JavaScript);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^\\.\\/|^\\.", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^(?:checkbox|radio)$", dialect = JavaScript);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^(?:checkbox|radio)$", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "^(?:focusinfocus|focusoutblur)$",
    dialect = JavaScript
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^(?:focusinfocus|focusoutblur)$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^(?:-f|--filter)$", dialect = JavaScript);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^(?:-f|--filter)$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "^(?:composes|compose-with)$",
    dialect = JavaScript
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^(?:composes|compose-with)$", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "^(?:VariableDeclarator|AssignmentExpression)$",
    dialect = JavaScript
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "^(?:VariableDeclarator|AssignmentExpression)$",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^(?:-d|--debug)$", dialect = JavaScript);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^(?:-d|--debug)$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^(?:==|===)$", dialect = JavaScript);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^(?:==|===)$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^(?:head|last)$", dialect = JavaScript);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^(?:head|last)$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^(?:init|get)$", dialect = JavaScript);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^(?:init|get)$", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^(?:init|set)$", dialect = JavaScript);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^(?:init|set)$", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^(?:pop|shift)$", dialect = JavaScript);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^(?:pop|shift)$", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^(?:a|area)$", dialect = JavaScript);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^(?:a|area)$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^(?:GET|HEAD)$", dialect = JavaScript);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^(?:GET|HEAD)$", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^(?:asset|webassembly)\\b", dialect = JavaScript);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^(?:asset|webassembly)\\b", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 9078usize,
        id: "c9b5c05b4b1e9117",
        pattern: "^(?:=+|-+)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-markdown/print/word.js",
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
        index: 11851usize,
        id: "fdbce5a4b8f03476",
        pattern: "^\\/|^[A-Z]:",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/fetching/tarball-fetcher/src/localTarballFetcher.ts",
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
        index: 9183usize,
        id: "9be59a747ebbbeea",
        pattern: "^(?:\\/|[A-Z]:|\\\\\\\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/sharing/ConsumeSharedPlugin.js",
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
        index: 9182usize,
        id: "53dd326c2aba420c",
        pattern: "^(?:\\/|(?:[A-Za-z]:)?[/\\\\|])",
        engine: "ECMAScript RegExp",
        url: "https://github.com/rollup/rollup/blob/34b8b924c815ec9413d7821f6fd54cc615584a51/browser/src/path.ts",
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
        index: 9116usize,
        id: "f26947c96977ed4d",
        pattern: "^(?:RestElement|(?:Experimental)?RestProperty)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/no-unused-vars.js",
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
        index: 12876usize,
        id: "811eca0e2aecddfa",
        pattern: "^text\\/|^application\\/(javascript|json)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/trace/snapshotServer.ts",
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
        index: 9255usize,
        id: "a7788bcd1f430977",
        pattern: "^(?:data|https?):",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/CssGenerator.js",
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
        index: 9179usize,
        id: "9f34d61f10239b2e",
        pattern: "^(?:\\/\\/|https?:\\/\\/|#)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/WebpackOptionsApply.js",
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
        index: 9181usize,
        id: "954d3dce4f22c55a",
        pattern: "^(?:\\/\\/|https?:\\/\\/|std:|jsr:|npm:)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/WebpackOptionsApply.js",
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
        index: 9180usize,
        id: "8df2272d7750bdf3",
        pattern: "^(?:\\/\\/|https?:\\/\\/|#|std:|jsr:|npm:)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/WebpackOptionsApply.js",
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
        index: 9300usize,
        id: "039160e1fd7ec05e",
        pattern: "^(?:parents|prev(?:Until|All))",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jquery/jquery/blob/71c0dd14927c41d1aab5ce5ef2687d7808a4186b/src/traversing.js",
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
        index: 9240usize,
        id: "b42630c41c3bef91",
        pattern: "^(?:assign|definePropert(?:y|ies)|freeze|setPrototypeOf)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/no-import-assign.js",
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
        index: 9109usize,
        id: "43a0c43a7756f62e",
        pattern: "^(?:Program|(?:Function|Class)(?:Declaration|Expression)|ArrowFunctionExpression)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/no-unsafe-finally.js",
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
        index: 9110usize,
        id: "0e1ff3afbc2ffae9",
        pattern: "^(?:Program|(?:Function|Class)(?:Declaration|Expression)|ArrowFunctionExpression|DoWhileStatement|WhileStatement|ForOfStatement|ForInStatement|ForStatement)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/no-unsafe-finally.js",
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
        index: 9111usize,
        id: "cb23187fad2a10a4",
        pattern: "^(?:Program|(?:Function|Class)(?:Declaration|Expression)|ArrowFunctionExpression|DoWhileStatement|WhileStatement|ForOfStatement|ForInStatement|ForStatement|SwitchStatement)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/no-unsafe-finally.js",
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
        index: 10784usize,
        id: "583e31d21ca4f75c",
        pattern: "^Import|^Export",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/packages/compiler-sfc/src/script/resolveType.ts",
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
        index: 9291usize,
        id: "79dae2a37124b859",
        pattern: "^(?:is|get)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/jest-source-map/src/SourceMapSupport.ts",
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
        index: 11795usize,
        id: "c5373e16ea843646",
        pattern: "^\\.\\/|^\\.",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/libnpmdiff/lib/untar.js",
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
        index: 9249usize,
        id: "342c972a4e6e48cd",
        pattern: "^(?:checkbox|radio)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jquery/jquery/blob/71c0dd14927c41d1aab5ce5ef2687d7808a4186b/src/var/rcheckableType.js",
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
        index: 9267usize,
        id: "426df4649f901bc9",
        pattern: "^(?:focusinfocus|focusoutblur)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jquery/jquery/blob/71c0dd14927c41d1aab5ce5ef2687d7808a4186b/src/event/trigger.js",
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
        index: 9055usize,
        id: "43cb73a826ec32c6",
        pattern: "^(?:-f|--filter)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/bin/vite.js",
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
        index: 9250usize,
        id: "43dea9364c731e8b",
        pattern: "^(?:composes|compose-with)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/CssParser.js",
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
        index: 9128usize,
        id: "5fa54fdc8b79ffcd",
        pattern: "^(?:VariableDeclarator|AssignmentExpression)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/prefer-const.js",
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
        index: 9054usize,
        id: "668b351405819463",
        pattern: "^(?:-d|--debug)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/bin/vite.js",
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
        index: 9079usize,
        id: "6d1c332d85341018",
        pattern: "^(?:==|===)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/yoda.js",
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
        index: 9273usize,
        id: "703049074b8fc7cd",
        pattern: "^(?:head|last)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/lodash/lodash/blob/a666ba591064c8011988275790ad7d625279f09c/lodash.js",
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
        index: 9286usize,
        id: "77241f9ff0ce2cc5",
        pattern: "^(?:init|get)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/no-dupe-keys.js",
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
        index: 9287usize,
        id: "901baeadf6c29ac9",
        pattern: "^(?:init|set)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/no-dupe-keys.js",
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
        index: 9302usize,
        id: "9e0218d44f3e9498",
        pattern: "^(?:pop|shift)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/lodash/lodash/blob/a666ba591064c8011988275790ad7d625279f09c/lodash.js",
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
        index: 9245usize,
        id: "c11c20ad6a294aef",
        pattern: "^(?:a|area)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jquery/jquery/blob/71c0dd14927c41d1aab5ce5ef2687d7808a4186b/src/attributes/prop.js",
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
        index: 9107usize,
        id: "eb2f1fe03117590d",
        pattern: "^(?:GET|HEAD)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jquery/jquery/blob/71c0dd14927c41d1aab5ce5ef2687d7808a4186b/src/ajax.js",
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
        index: 9239usize,
        id: "16caf108f817ad91",
        pattern: "^(?:asset|webassembly)\\b",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/NormalModule.js",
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
    fn setup_rust_c9b5c05b4b1e9117(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C9B5C05B4B1E9117,
        GROUP_NAME,
        "count_rust_pattern_c9b5c05b4b1e9117"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c9b5c05b4b1e9117)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c9b5c05b4b1e9117)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c9b5c05b4b1e9117)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c9b5c05b4b1e9117)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c9b5c05b4b1e9117)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c9b5c05b4b1e9117)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c9b5c05b4b1e9117)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c9b5c05b4b1e9117)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c9b5c05b4b1e9117)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c9b5c05b4b1e9117)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c9b5c05b4b1e9117)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c9b5c05b4b1e9117)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c9b5c05b4b1e9117)]
    fn rust_c9b5c05b4b1e9117(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c9b5c05b4b1e9117"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c9b5c05b4b1e9117(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C9B5C05B4B1E9117,
        GROUP_NAME,
        "count_rust_pattern_c9b5c05b4b1e9117"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c9b5c05b4b1e9117)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c9b5c05b4b1e9117)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c9b5c05b4b1e9117)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c9b5c05b4b1e9117)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c9b5c05b4b1e9117)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c9b5c05b4b1e9117)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c9b5c05b4b1e9117)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c9b5c05b4b1e9117)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c9b5c05b4b1e9117)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c9b5c05b4b1e9117)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c9b5c05b4b1e9117)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c9b5c05b4b1e9117)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c9b5c05b4b1e9117)]
    fn reference_c9b5c05b4b1e9117(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c9b5c05b4b1e9117"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fdbce5a4b8f03476(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_FDBCE5A4B8F03476, GROUP_NAME, "count_rust_a_z_fdbce5a4b8f03476")]
    #[bench::empty(args = (0usize), setup = setup_rust_fdbce5a4b8f03476)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fdbce5a4b8f03476)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fdbce5a4b8f03476)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fdbce5a4b8f03476)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fdbce5a4b8f03476)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fdbce5a4b8f03476)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fdbce5a4b8f03476)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fdbce5a4b8f03476)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fdbce5a4b8f03476)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fdbce5a4b8f03476)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fdbce5a4b8f03476)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fdbce5a4b8f03476)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fdbce5a4b8f03476)]
    fn rust_fdbce5a4b8f03476(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fdbce5a4b8f03476"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fdbce5a4b8f03476(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FDBCE5A4B8F03476,
        GROUP_NAME,
        "count_rust_a_z_fdbce5a4b8f03476"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fdbce5a4b8f03476)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fdbce5a4b8f03476)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fdbce5a4b8f03476)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fdbce5a4b8f03476)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fdbce5a4b8f03476)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fdbce5a4b8f03476)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fdbce5a4b8f03476)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fdbce5a4b8f03476)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fdbce5a4b8f03476)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fdbce5a4b8f03476)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fdbce5a4b8f03476)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fdbce5a4b8f03476)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fdbce5a4b8f03476)]
    fn reference_fdbce5a4b8f03476(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fdbce5a4b8f03476"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9be59a747ebbbeea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_9BE59A747EBBBEEA, GROUP_NAME, "count_rust_a_z_9be59a747ebbbeea")]
    #[bench::empty(args = (0usize), setup = setup_rust_9be59a747ebbbeea)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9be59a747ebbbeea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9be59a747ebbbeea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9be59a747ebbbeea)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9be59a747ebbbeea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9be59a747ebbbeea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9be59a747ebbbeea)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9be59a747ebbbeea)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9be59a747ebbbeea)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9be59a747ebbbeea)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9be59a747ebbbeea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9be59a747ebbbeea)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9be59a747ebbbeea)]
    fn rust_9be59a747ebbbeea(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9be59a747ebbbeea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9be59a747ebbbeea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9BE59A747EBBBEEA,
        GROUP_NAME,
        "count_rust_a_z_9be59a747ebbbeea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9be59a747ebbbeea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9be59a747ebbbeea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9be59a747ebbbeea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9be59a747ebbbeea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9be59a747ebbbeea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9be59a747ebbbeea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9be59a747ebbbeea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9be59a747ebbbeea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9be59a747ebbbeea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9be59a747ebbbeea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9be59a747ebbbeea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9be59a747ebbbeea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9be59a747ebbbeea)]
    fn reference_9be59a747ebbbeea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9be59a747ebbbeea"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_53dd326c2aba420c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_53DD326C2ABA420C,
        GROUP_NAME,
        "count_rust_a_za_z_53dd326c2aba420c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_53dd326c2aba420c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_53dd326c2aba420c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_53dd326c2aba420c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_53dd326c2aba420c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_53dd326c2aba420c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_53dd326c2aba420c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_53dd326c2aba420c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_53dd326c2aba420c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_53dd326c2aba420c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_53dd326c2aba420c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_53dd326c2aba420c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_53dd326c2aba420c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_53dd326c2aba420c)]
    fn rust_53dd326c2aba420c(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_53dd326c2aba420c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_53dd326c2aba420c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_53DD326C2ABA420C,
        GROUP_NAME,
        "count_rust_a_za_z_53dd326c2aba420c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_53dd326c2aba420c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_53dd326c2aba420c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_53dd326c2aba420c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_53dd326c2aba420c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_53dd326c2aba420c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_53dd326c2aba420c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_53dd326c2aba420c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_53dd326c2aba420c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_53dd326c2aba420c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_53dd326c2aba420c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_53dd326c2aba420c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_53dd326c2aba420c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_53dd326c2aba420c)]
    fn reference_53dd326c2aba420c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_53dd326c2aba420c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f26947c96977ed4d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F26947C96977ED4D,
        GROUP_NAME,
        "count_rust_restelement_experimental_res_f26947c96977ed4d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f26947c96977ed4d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f26947c96977ed4d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f26947c96977ed4d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f26947c96977ed4d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f26947c96977ed4d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f26947c96977ed4d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f26947c96977ed4d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f26947c96977ed4d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f26947c96977ed4d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f26947c96977ed4d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f26947c96977ed4d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f26947c96977ed4d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f26947c96977ed4d)]
    fn rust_f26947c96977ed4d(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f26947c96977ed4d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f26947c96977ed4d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F26947C96977ED4D,
        GROUP_NAME,
        "count_rust_restelement_experimental_res_f26947c96977ed4d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f26947c96977ed4d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f26947c96977ed4d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f26947c96977ed4d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f26947c96977ed4d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f26947c96977ed4d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f26947c96977ed4d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f26947c96977ed4d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f26947c96977ed4d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f26947c96977ed4d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f26947c96977ed4d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f26947c96977ed4d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f26947c96977ed4d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f26947c96977ed4d)]
    fn reference_f26947c96977ed4d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f26947c96977ed4d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_811eca0e2aecddfa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_811ECA0E2AECDDFA,
        GROUP_NAME,
        "count_rust_text_application_javascript_811eca0e2aecddfa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_811eca0e2aecddfa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_811eca0e2aecddfa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_811eca0e2aecddfa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_811eca0e2aecddfa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_811eca0e2aecddfa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_811eca0e2aecddfa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_811eca0e2aecddfa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_811eca0e2aecddfa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_811eca0e2aecddfa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_811eca0e2aecddfa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_811eca0e2aecddfa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_811eca0e2aecddfa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_811eca0e2aecddfa)]
    fn rust_811eca0e2aecddfa(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_811eca0e2aecddfa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_811eca0e2aecddfa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_811ECA0E2AECDDFA,
        GROUP_NAME,
        "count_rust_text_application_javascript_811eca0e2aecddfa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_811eca0e2aecddfa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_811eca0e2aecddfa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_811eca0e2aecddfa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_811eca0e2aecddfa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_811eca0e2aecddfa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_811eca0e2aecddfa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_811eca0e2aecddfa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_811eca0e2aecddfa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_811eca0e2aecddfa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_811eca0e2aecddfa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_811eca0e2aecddfa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_811eca0e2aecddfa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_811eca0e2aecddfa)]
    fn reference_811eca0e2aecddfa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_811eca0e2aecddfa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a7788bcd1f430977(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A7788BCD1F430977,
        GROUP_NAME,
        "count_rust_data_https_a7788bcd1f430977"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a7788bcd1f430977)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a7788bcd1f430977)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a7788bcd1f430977)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a7788bcd1f430977)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a7788bcd1f430977)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a7788bcd1f430977)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a7788bcd1f430977)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a7788bcd1f430977)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a7788bcd1f430977)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a7788bcd1f430977)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a7788bcd1f430977)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a7788bcd1f430977)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a7788bcd1f430977)]
    fn rust_a7788bcd1f430977(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a7788bcd1f430977"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a7788bcd1f430977(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A7788BCD1F430977,
        GROUP_NAME,
        "count_rust_data_https_a7788bcd1f430977"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a7788bcd1f430977)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a7788bcd1f430977)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a7788bcd1f430977)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a7788bcd1f430977)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a7788bcd1f430977)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a7788bcd1f430977)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a7788bcd1f430977)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a7788bcd1f430977)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a7788bcd1f430977)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a7788bcd1f430977)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a7788bcd1f430977)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a7788bcd1f430977)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a7788bcd1f430977)]
    fn reference_a7788bcd1f430977(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a7788bcd1f430977"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9f34d61f10239b2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_9F34D61F10239B2E, GROUP_NAME, "count_rust_https_9f34d61f10239b2e")]
    #[bench::empty(args = (0usize), setup = setup_rust_9f34d61f10239b2e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9f34d61f10239b2e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9f34d61f10239b2e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9f34d61f10239b2e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9f34d61f10239b2e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9f34d61f10239b2e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9f34d61f10239b2e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9f34d61f10239b2e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9f34d61f10239b2e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9f34d61f10239b2e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9f34d61f10239b2e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9f34d61f10239b2e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9f34d61f10239b2e)]
    fn rust_9f34d61f10239b2e(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9f34d61f10239b2e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9f34d61f10239b2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9F34D61F10239B2E,
        GROUP_NAME,
        "count_rust_https_9f34d61f10239b2e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9f34d61f10239b2e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9f34d61f10239b2e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9f34d61f10239b2e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9f34d61f10239b2e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9f34d61f10239b2e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9f34d61f10239b2e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9f34d61f10239b2e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9f34d61f10239b2e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9f34d61f10239b2e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9f34d61f10239b2e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9f34d61f10239b2e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9f34d61f10239b2e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9f34d61f10239b2e)]
    fn reference_9f34d61f10239b2e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9f34d61f10239b2e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_954d3dce4f22c55a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_954D3DCE4F22C55A,
        GROUP_NAME,
        "count_rust_https_std_jsr_npm_954d3dce4f22c55a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_954d3dce4f22c55a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_954d3dce4f22c55a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_954d3dce4f22c55a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_954d3dce4f22c55a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_954d3dce4f22c55a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_954d3dce4f22c55a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_954d3dce4f22c55a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_954d3dce4f22c55a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_954d3dce4f22c55a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_954d3dce4f22c55a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_954d3dce4f22c55a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_954d3dce4f22c55a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_954d3dce4f22c55a)]
    fn rust_954d3dce4f22c55a(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_954d3dce4f22c55a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_954d3dce4f22c55a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_954D3DCE4F22C55A,
        GROUP_NAME,
        "count_rust_https_std_jsr_npm_954d3dce4f22c55a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_954d3dce4f22c55a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_954d3dce4f22c55a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_954d3dce4f22c55a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_954d3dce4f22c55a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_954d3dce4f22c55a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_954d3dce4f22c55a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_954d3dce4f22c55a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_954d3dce4f22c55a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_954d3dce4f22c55a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_954d3dce4f22c55a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_954d3dce4f22c55a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_954d3dce4f22c55a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_954d3dce4f22c55a)]
    fn reference_954d3dce4f22c55a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_954d3dce4f22c55a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8df2272d7750bdf3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8DF2272D7750BDF3,
        GROUP_NAME,
        "count_rust_https_std_jsr_npm_8df2272d7750bdf3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8df2272d7750bdf3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8df2272d7750bdf3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8df2272d7750bdf3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8df2272d7750bdf3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8df2272d7750bdf3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8df2272d7750bdf3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8df2272d7750bdf3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8df2272d7750bdf3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8df2272d7750bdf3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8df2272d7750bdf3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8df2272d7750bdf3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8df2272d7750bdf3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8df2272d7750bdf3)]
    fn rust_8df2272d7750bdf3(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8df2272d7750bdf3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8df2272d7750bdf3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8DF2272D7750BDF3,
        GROUP_NAME,
        "count_rust_https_std_jsr_npm_8df2272d7750bdf3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8df2272d7750bdf3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8df2272d7750bdf3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8df2272d7750bdf3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8df2272d7750bdf3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8df2272d7750bdf3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8df2272d7750bdf3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8df2272d7750bdf3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8df2272d7750bdf3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8df2272d7750bdf3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8df2272d7750bdf3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8df2272d7750bdf3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8df2272d7750bdf3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8df2272d7750bdf3)]
    fn reference_8df2272d7750bdf3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8df2272d7750bdf3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_039160e1fd7ec05e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_039160E1FD7EC05E,
        GROUP_NAME,
        "count_rust_parents_prev_until_all_039160e1fd7ec05e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_039160e1fd7ec05e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_039160e1fd7ec05e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_039160e1fd7ec05e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_039160e1fd7ec05e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_039160e1fd7ec05e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_039160e1fd7ec05e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_039160e1fd7ec05e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_039160e1fd7ec05e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_039160e1fd7ec05e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_039160e1fd7ec05e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_039160e1fd7ec05e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_039160e1fd7ec05e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_039160e1fd7ec05e)]
    fn rust_039160e1fd7ec05e(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_039160e1fd7ec05e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_039160e1fd7ec05e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_039160E1FD7EC05E,
        GROUP_NAME,
        "count_rust_parents_prev_until_all_039160e1fd7ec05e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_039160e1fd7ec05e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_039160e1fd7ec05e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_039160e1fd7ec05e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_039160e1fd7ec05e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_039160e1fd7ec05e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_039160e1fd7ec05e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_039160e1fd7ec05e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_039160e1fd7ec05e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_039160e1fd7ec05e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_039160e1fd7ec05e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_039160e1fd7ec05e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_039160e1fd7ec05e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_039160e1fd7ec05e)]
    fn reference_039160e1fd7ec05e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_039160e1fd7ec05e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b42630c41c3bef91(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B42630C41C3BEF91,
        GROUP_NAME,
        "count_rust_assign_definepropert_y_ies_b42630c41c3bef91"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b42630c41c3bef91)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b42630c41c3bef91)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b42630c41c3bef91)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b42630c41c3bef91)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b42630c41c3bef91)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b42630c41c3bef91)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b42630c41c3bef91)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b42630c41c3bef91)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b42630c41c3bef91)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b42630c41c3bef91)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b42630c41c3bef91)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b42630c41c3bef91)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b42630c41c3bef91)]
    fn rust_b42630c41c3bef91(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b42630c41c3bef91"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b42630c41c3bef91(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B42630C41C3BEF91,
        GROUP_NAME,
        "count_rust_assign_definepropert_y_ies_b42630c41c3bef91"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b42630c41c3bef91)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b42630c41c3bef91)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b42630c41c3bef91)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b42630c41c3bef91)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b42630c41c3bef91)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b42630c41c3bef91)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b42630c41c3bef91)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b42630c41c3bef91)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b42630c41c3bef91)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b42630c41c3bef91)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b42630c41c3bef91)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b42630c41c3bef91)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b42630c41c3bef91)]
    fn reference_b42630c41c3bef91(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b42630c41c3bef91"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_43a0c43a7756f62e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_43A0C43A7756F62E,
        GROUP_NAME,
        "count_rust_program_function_class_decla_43a0c43a7756f62e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_43a0c43a7756f62e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_43a0c43a7756f62e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_43a0c43a7756f62e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_43a0c43a7756f62e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_43a0c43a7756f62e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_43a0c43a7756f62e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_43a0c43a7756f62e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_43a0c43a7756f62e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_43a0c43a7756f62e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_43a0c43a7756f62e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_43a0c43a7756f62e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_43a0c43a7756f62e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_43a0c43a7756f62e)]
    fn rust_43a0c43a7756f62e(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_43a0c43a7756f62e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_43a0c43a7756f62e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_43A0C43A7756F62E,
        GROUP_NAME,
        "count_rust_program_function_class_decla_43a0c43a7756f62e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_43a0c43a7756f62e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_43a0c43a7756f62e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_43a0c43a7756f62e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_43a0c43a7756f62e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_43a0c43a7756f62e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_43a0c43a7756f62e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_43a0c43a7756f62e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_43a0c43a7756f62e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_43a0c43a7756f62e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_43a0c43a7756f62e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_43a0c43a7756f62e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_43a0c43a7756f62e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_43a0c43a7756f62e)]
    fn reference_43a0c43a7756f62e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_43a0c43a7756f62e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0e1ff3afbc2ffae9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0E1FF3AFBC2FFAE9,
        GROUP_NAME,
        "count_rust_program_function_class_decla_0e1ff3afbc2ffae9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0e1ff3afbc2ffae9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0e1ff3afbc2ffae9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0e1ff3afbc2ffae9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0e1ff3afbc2ffae9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0e1ff3afbc2ffae9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0e1ff3afbc2ffae9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0e1ff3afbc2ffae9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0e1ff3afbc2ffae9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0e1ff3afbc2ffae9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0e1ff3afbc2ffae9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0e1ff3afbc2ffae9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0e1ff3afbc2ffae9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0e1ff3afbc2ffae9)]
    fn rust_0e1ff3afbc2ffae9(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0e1ff3afbc2ffae9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0e1ff3afbc2ffae9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0E1FF3AFBC2FFAE9,
        GROUP_NAME,
        "count_rust_program_function_class_decla_0e1ff3afbc2ffae9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0e1ff3afbc2ffae9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0e1ff3afbc2ffae9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0e1ff3afbc2ffae9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0e1ff3afbc2ffae9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0e1ff3afbc2ffae9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0e1ff3afbc2ffae9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0e1ff3afbc2ffae9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0e1ff3afbc2ffae9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0e1ff3afbc2ffae9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0e1ff3afbc2ffae9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0e1ff3afbc2ffae9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0e1ff3afbc2ffae9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0e1ff3afbc2ffae9)]
    fn reference_0e1ff3afbc2ffae9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0e1ff3afbc2ffae9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cb23187fad2a10a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CB23187FAD2A10A4,
        GROUP_NAME,
        "count_rust_program_function_class_decla_cb23187fad2a10a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cb23187fad2a10a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cb23187fad2a10a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cb23187fad2a10a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cb23187fad2a10a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cb23187fad2a10a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cb23187fad2a10a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cb23187fad2a10a4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cb23187fad2a10a4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cb23187fad2a10a4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cb23187fad2a10a4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cb23187fad2a10a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cb23187fad2a10a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cb23187fad2a10a4)]
    fn rust_cb23187fad2a10a4(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cb23187fad2a10a4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cb23187fad2a10a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CB23187FAD2A10A4,
        GROUP_NAME,
        "count_rust_program_function_class_decla_cb23187fad2a10a4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cb23187fad2a10a4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cb23187fad2a10a4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cb23187fad2a10a4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cb23187fad2a10a4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cb23187fad2a10a4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cb23187fad2a10a4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cb23187fad2a10a4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cb23187fad2a10a4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cb23187fad2a10a4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cb23187fad2a10a4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cb23187fad2a10a4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cb23187fad2a10a4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cb23187fad2a10a4)]
    fn reference_cb23187fad2a10a4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cb23187fad2a10a4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_583e31d21ca4f75c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_583E31D21CA4F75C,
        GROUP_NAME,
        "count_rust_import_export_583e31d21ca4f75c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_583e31d21ca4f75c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_583e31d21ca4f75c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_583e31d21ca4f75c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_583e31d21ca4f75c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_583e31d21ca4f75c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_583e31d21ca4f75c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_583e31d21ca4f75c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_583e31d21ca4f75c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_583e31d21ca4f75c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_583e31d21ca4f75c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_583e31d21ca4f75c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_583e31d21ca4f75c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_583e31d21ca4f75c)]
    fn rust_583e31d21ca4f75c(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_583e31d21ca4f75c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_583e31d21ca4f75c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_583E31D21CA4F75C,
        GROUP_NAME,
        "count_rust_import_export_583e31d21ca4f75c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_583e31d21ca4f75c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_583e31d21ca4f75c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_583e31d21ca4f75c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_583e31d21ca4f75c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_583e31d21ca4f75c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_583e31d21ca4f75c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_583e31d21ca4f75c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_583e31d21ca4f75c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_583e31d21ca4f75c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_583e31d21ca4f75c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_583e31d21ca4f75c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_583e31d21ca4f75c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_583e31d21ca4f75c)]
    fn reference_583e31d21ca4f75c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_583e31d21ca4f75c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_79dae2a37124b859(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_79DAE2A37124B859,
        GROUP_NAME,
        "count_rust_is_get_79dae2a37124b859"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_79dae2a37124b859)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_79dae2a37124b859)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_79dae2a37124b859)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_79dae2a37124b859)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_79dae2a37124b859)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_79dae2a37124b859)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_79dae2a37124b859)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_79dae2a37124b859)]
    #[bench::space_run(args = (8usize), setup = setup_rust_79dae2a37124b859)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_79dae2a37124b859)]
    #[bench::alternating(args = (10usize), setup = setup_rust_79dae2a37124b859)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_79dae2a37124b859)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_79dae2a37124b859)]
    fn rust_79dae2a37124b859(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_79dae2a37124b859"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_79dae2a37124b859(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_79DAE2A37124B859,
        GROUP_NAME,
        "count_rust_is_get_79dae2a37124b859"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_79dae2a37124b859)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_79dae2a37124b859)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_79dae2a37124b859)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_79dae2a37124b859)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_79dae2a37124b859)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_79dae2a37124b859)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_79dae2a37124b859)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_79dae2a37124b859)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_79dae2a37124b859)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_79dae2a37124b859)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_79dae2a37124b859)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_79dae2a37124b859)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_79dae2a37124b859)]
    fn reference_79dae2a37124b859(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_79dae2a37124b859"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c5373e16ea843646(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C5373E16EA843646,
        GROUP_NAME,
        "count_rust_pattern_c5373e16ea843646"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c5373e16ea843646)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c5373e16ea843646)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c5373e16ea843646)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c5373e16ea843646)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c5373e16ea843646)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c5373e16ea843646)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c5373e16ea843646)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c5373e16ea843646)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c5373e16ea843646)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c5373e16ea843646)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c5373e16ea843646)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c5373e16ea843646)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c5373e16ea843646)]
    fn rust_c5373e16ea843646(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c5373e16ea843646"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c5373e16ea843646(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C5373E16EA843646,
        GROUP_NAME,
        "count_rust_pattern_c5373e16ea843646"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c5373e16ea843646)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c5373e16ea843646)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c5373e16ea843646)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c5373e16ea843646)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c5373e16ea843646)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c5373e16ea843646)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c5373e16ea843646)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c5373e16ea843646)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c5373e16ea843646)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c5373e16ea843646)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c5373e16ea843646)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c5373e16ea843646)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c5373e16ea843646)]
    fn reference_c5373e16ea843646(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c5373e16ea843646"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_342c972a4e6e48cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_342C972A4E6E48CD,
        GROUP_NAME,
        "count_rust_checkbox_radio_342c972a4e6e48cd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_342c972a4e6e48cd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_342c972a4e6e48cd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_342c972a4e6e48cd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_342c972a4e6e48cd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_342c972a4e6e48cd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_342c972a4e6e48cd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_342c972a4e6e48cd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_342c972a4e6e48cd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_342c972a4e6e48cd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_342c972a4e6e48cd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_342c972a4e6e48cd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_342c972a4e6e48cd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_342c972a4e6e48cd)]
    fn rust_342c972a4e6e48cd(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_342c972a4e6e48cd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_342c972a4e6e48cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_342C972A4E6E48CD,
        GROUP_NAME,
        "count_rust_checkbox_radio_342c972a4e6e48cd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_342c972a4e6e48cd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_342c972a4e6e48cd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_342c972a4e6e48cd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_342c972a4e6e48cd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_342c972a4e6e48cd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_342c972a4e6e48cd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_342c972a4e6e48cd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_342c972a4e6e48cd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_342c972a4e6e48cd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_342c972a4e6e48cd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_342c972a4e6e48cd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_342c972a4e6e48cd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_342c972a4e6e48cd)]
    fn reference_342c972a4e6e48cd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_342c972a4e6e48cd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_426df4649f901bc9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_426DF4649F901BC9,
        GROUP_NAME,
        "count_rust_focusinfocus_focusoutblur_426df4649f901bc9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_426df4649f901bc9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_426df4649f901bc9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_426df4649f901bc9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_426df4649f901bc9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_426df4649f901bc9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_426df4649f901bc9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_426df4649f901bc9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_426df4649f901bc9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_426df4649f901bc9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_426df4649f901bc9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_426df4649f901bc9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_426df4649f901bc9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_426df4649f901bc9)]
    fn rust_426df4649f901bc9(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_426df4649f901bc9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_426df4649f901bc9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_426DF4649F901BC9,
        GROUP_NAME,
        "count_rust_focusinfocus_focusoutblur_426df4649f901bc9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_426df4649f901bc9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_426df4649f901bc9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_426df4649f901bc9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_426df4649f901bc9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_426df4649f901bc9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_426df4649f901bc9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_426df4649f901bc9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_426df4649f901bc9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_426df4649f901bc9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_426df4649f901bc9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_426df4649f901bc9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_426df4649f901bc9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_426df4649f901bc9)]
    fn reference_426df4649f901bc9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_426df4649f901bc9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_43cb73a826ec32c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_43CB73A826EC32C6,
        GROUP_NAME,
        "count_rust_f_filter_43cb73a826ec32c6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_43cb73a826ec32c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_43cb73a826ec32c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_43cb73a826ec32c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_43cb73a826ec32c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_43cb73a826ec32c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_43cb73a826ec32c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_43cb73a826ec32c6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_43cb73a826ec32c6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_43cb73a826ec32c6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_43cb73a826ec32c6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_43cb73a826ec32c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_43cb73a826ec32c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_43cb73a826ec32c6)]
    fn rust_43cb73a826ec32c6(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_43cb73a826ec32c6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_43cb73a826ec32c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_43CB73A826EC32C6,
        GROUP_NAME,
        "count_rust_f_filter_43cb73a826ec32c6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_43cb73a826ec32c6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_43cb73a826ec32c6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_43cb73a826ec32c6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_43cb73a826ec32c6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_43cb73a826ec32c6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_43cb73a826ec32c6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_43cb73a826ec32c6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_43cb73a826ec32c6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_43cb73a826ec32c6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_43cb73a826ec32c6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_43cb73a826ec32c6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_43cb73a826ec32c6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_43cb73a826ec32c6)]
    fn reference_43cb73a826ec32c6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_43cb73a826ec32c6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_43dea9364c731e8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_43DEA9364C731E8B,
        GROUP_NAME,
        "count_rust_composes_compose_with_43dea9364c731e8b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_43dea9364c731e8b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_43dea9364c731e8b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_43dea9364c731e8b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_43dea9364c731e8b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_43dea9364c731e8b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_43dea9364c731e8b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_43dea9364c731e8b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_43dea9364c731e8b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_43dea9364c731e8b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_43dea9364c731e8b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_43dea9364c731e8b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_43dea9364c731e8b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_43dea9364c731e8b)]
    fn rust_43dea9364c731e8b(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_43dea9364c731e8b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_43dea9364c731e8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_43DEA9364C731E8B,
        GROUP_NAME,
        "count_rust_composes_compose_with_43dea9364c731e8b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_43dea9364c731e8b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_43dea9364c731e8b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_43dea9364c731e8b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_43dea9364c731e8b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_43dea9364c731e8b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_43dea9364c731e8b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_43dea9364c731e8b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_43dea9364c731e8b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_43dea9364c731e8b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_43dea9364c731e8b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_43dea9364c731e8b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_43dea9364c731e8b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_43dea9364c731e8b)]
    fn reference_43dea9364c731e8b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_43dea9364c731e8b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5fa54fdc8b79ffcd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5FA54FDC8B79FFCD,
        GROUP_NAME,
        "count_rust_variabledeclarator_assignmen_5fa54fdc8b79ffcd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5fa54fdc8b79ffcd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5fa54fdc8b79ffcd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5fa54fdc8b79ffcd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5fa54fdc8b79ffcd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5fa54fdc8b79ffcd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5fa54fdc8b79ffcd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5fa54fdc8b79ffcd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5fa54fdc8b79ffcd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5fa54fdc8b79ffcd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5fa54fdc8b79ffcd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5fa54fdc8b79ffcd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5fa54fdc8b79ffcd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5fa54fdc8b79ffcd)]
    fn rust_5fa54fdc8b79ffcd(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5fa54fdc8b79ffcd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5fa54fdc8b79ffcd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5FA54FDC8B79FFCD,
        GROUP_NAME,
        "count_rust_variabledeclarator_assignmen_5fa54fdc8b79ffcd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5fa54fdc8b79ffcd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5fa54fdc8b79ffcd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5fa54fdc8b79ffcd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5fa54fdc8b79ffcd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5fa54fdc8b79ffcd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5fa54fdc8b79ffcd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5fa54fdc8b79ffcd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5fa54fdc8b79ffcd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5fa54fdc8b79ffcd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5fa54fdc8b79ffcd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5fa54fdc8b79ffcd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5fa54fdc8b79ffcd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5fa54fdc8b79ffcd)]
    fn reference_5fa54fdc8b79ffcd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5fa54fdc8b79ffcd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_668b351405819463(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_668B351405819463,
        GROUP_NAME,
        "count_rust_d_debug_668b351405819463"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_668b351405819463)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_668b351405819463)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_668b351405819463)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_668b351405819463)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_668b351405819463)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_668b351405819463)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_668b351405819463)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_668b351405819463)]
    #[bench::space_run(args = (8usize), setup = setup_rust_668b351405819463)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_668b351405819463)]
    #[bench::alternating(args = (10usize), setup = setup_rust_668b351405819463)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_668b351405819463)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_668b351405819463)]
    fn rust_668b351405819463(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_668b351405819463"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_668b351405819463(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_668B351405819463,
        GROUP_NAME,
        "count_rust_d_debug_668b351405819463"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_668b351405819463)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_668b351405819463)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_668b351405819463)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_668b351405819463)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_668b351405819463)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_668b351405819463)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_668b351405819463)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_668b351405819463)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_668b351405819463)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_668b351405819463)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_668b351405819463)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_668b351405819463)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_668b351405819463)]
    fn reference_668b351405819463(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_668b351405819463"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6d1c332d85341018(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6D1C332D85341018,
        GROUP_NAME,
        "count_rust_pattern_6d1c332d85341018"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6d1c332d85341018)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6d1c332d85341018)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6d1c332d85341018)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6d1c332d85341018)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6d1c332d85341018)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6d1c332d85341018)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6d1c332d85341018)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6d1c332d85341018)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6d1c332d85341018)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6d1c332d85341018)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6d1c332d85341018)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6d1c332d85341018)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6d1c332d85341018)]
    fn rust_6d1c332d85341018(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6d1c332d85341018"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6d1c332d85341018(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6D1C332D85341018,
        GROUP_NAME,
        "count_rust_pattern_6d1c332d85341018"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6d1c332d85341018)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6d1c332d85341018)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6d1c332d85341018)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6d1c332d85341018)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6d1c332d85341018)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6d1c332d85341018)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6d1c332d85341018)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6d1c332d85341018)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6d1c332d85341018)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6d1c332d85341018)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6d1c332d85341018)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6d1c332d85341018)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6d1c332d85341018)]
    fn reference_6d1c332d85341018(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6d1c332d85341018"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_703049074b8fc7cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_703049074B8FC7CD,
        GROUP_NAME,
        "count_rust_head_last_703049074b8fc7cd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_703049074b8fc7cd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_703049074b8fc7cd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_703049074b8fc7cd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_703049074b8fc7cd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_703049074b8fc7cd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_703049074b8fc7cd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_703049074b8fc7cd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_703049074b8fc7cd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_703049074b8fc7cd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_703049074b8fc7cd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_703049074b8fc7cd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_703049074b8fc7cd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_703049074b8fc7cd)]
    fn rust_703049074b8fc7cd(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_703049074b8fc7cd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_703049074b8fc7cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_703049074B8FC7CD,
        GROUP_NAME,
        "count_rust_head_last_703049074b8fc7cd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_703049074b8fc7cd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_703049074b8fc7cd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_703049074b8fc7cd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_703049074b8fc7cd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_703049074b8fc7cd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_703049074b8fc7cd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_703049074b8fc7cd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_703049074b8fc7cd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_703049074b8fc7cd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_703049074b8fc7cd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_703049074b8fc7cd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_703049074b8fc7cd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_703049074b8fc7cd)]
    fn reference_703049074b8fc7cd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_703049074b8fc7cd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_77241f9ff0ce2cc5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_77241F9FF0CE2CC5,
        GROUP_NAME,
        "count_rust_init_get_77241f9ff0ce2cc5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_77241f9ff0ce2cc5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_77241f9ff0ce2cc5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_77241f9ff0ce2cc5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_77241f9ff0ce2cc5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_77241f9ff0ce2cc5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_77241f9ff0ce2cc5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_77241f9ff0ce2cc5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_77241f9ff0ce2cc5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_77241f9ff0ce2cc5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_77241f9ff0ce2cc5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_77241f9ff0ce2cc5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_77241f9ff0ce2cc5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_77241f9ff0ce2cc5)]
    fn rust_77241f9ff0ce2cc5(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_77241f9ff0ce2cc5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_77241f9ff0ce2cc5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_77241F9FF0CE2CC5,
        GROUP_NAME,
        "count_rust_init_get_77241f9ff0ce2cc5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_77241f9ff0ce2cc5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_77241f9ff0ce2cc5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_77241f9ff0ce2cc5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_77241f9ff0ce2cc5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_77241f9ff0ce2cc5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_77241f9ff0ce2cc5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_77241f9ff0ce2cc5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_77241f9ff0ce2cc5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_77241f9ff0ce2cc5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_77241f9ff0ce2cc5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_77241f9ff0ce2cc5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_77241f9ff0ce2cc5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_77241f9ff0ce2cc5)]
    fn reference_77241f9ff0ce2cc5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_77241f9ff0ce2cc5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_901baeadf6c29ac9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_901BAEADF6C29AC9,
        GROUP_NAME,
        "count_rust_init_set_901baeadf6c29ac9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_901baeadf6c29ac9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_901baeadf6c29ac9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_901baeadf6c29ac9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_901baeadf6c29ac9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_901baeadf6c29ac9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_901baeadf6c29ac9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_901baeadf6c29ac9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_901baeadf6c29ac9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_901baeadf6c29ac9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_901baeadf6c29ac9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_901baeadf6c29ac9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_901baeadf6c29ac9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_901baeadf6c29ac9)]
    fn rust_901baeadf6c29ac9(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_901baeadf6c29ac9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_901baeadf6c29ac9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_901BAEADF6C29AC9,
        GROUP_NAME,
        "count_rust_init_set_901baeadf6c29ac9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_901baeadf6c29ac9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_901baeadf6c29ac9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_901baeadf6c29ac9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_901baeadf6c29ac9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_901baeadf6c29ac9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_901baeadf6c29ac9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_901baeadf6c29ac9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_901baeadf6c29ac9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_901baeadf6c29ac9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_901baeadf6c29ac9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_901baeadf6c29ac9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_901baeadf6c29ac9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_901baeadf6c29ac9)]
    fn reference_901baeadf6c29ac9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_901baeadf6c29ac9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9e0218d44f3e9498(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9E0218D44F3E9498,
        GROUP_NAME,
        "count_rust_pop_shift_9e0218d44f3e9498"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9e0218d44f3e9498)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9e0218d44f3e9498)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9e0218d44f3e9498)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9e0218d44f3e9498)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9e0218d44f3e9498)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9e0218d44f3e9498)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9e0218d44f3e9498)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9e0218d44f3e9498)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9e0218d44f3e9498)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9e0218d44f3e9498)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9e0218d44f3e9498)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9e0218d44f3e9498)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9e0218d44f3e9498)]
    fn rust_9e0218d44f3e9498(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9e0218d44f3e9498"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9e0218d44f3e9498(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9E0218D44F3E9498,
        GROUP_NAME,
        "count_rust_pop_shift_9e0218d44f3e9498"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9e0218d44f3e9498)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9e0218d44f3e9498)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9e0218d44f3e9498)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9e0218d44f3e9498)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9e0218d44f3e9498)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9e0218d44f3e9498)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9e0218d44f3e9498)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9e0218d44f3e9498)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9e0218d44f3e9498)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9e0218d44f3e9498)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9e0218d44f3e9498)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9e0218d44f3e9498)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9e0218d44f3e9498)]
    fn reference_9e0218d44f3e9498(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9e0218d44f3e9498"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c11c20ad6a294aef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C11C20AD6A294AEF,
        GROUP_NAME,
        "count_rust_a_area_c11c20ad6a294aef"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c11c20ad6a294aef)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c11c20ad6a294aef)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c11c20ad6a294aef)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c11c20ad6a294aef)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c11c20ad6a294aef)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c11c20ad6a294aef)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c11c20ad6a294aef)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c11c20ad6a294aef)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c11c20ad6a294aef)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c11c20ad6a294aef)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c11c20ad6a294aef)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c11c20ad6a294aef)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c11c20ad6a294aef)]
    fn rust_c11c20ad6a294aef(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c11c20ad6a294aef"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c11c20ad6a294aef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C11C20AD6A294AEF,
        GROUP_NAME,
        "count_rust_a_area_c11c20ad6a294aef"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c11c20ad6a294aef)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c11c20ad6a294aef)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c11c20ad6a294aef)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c11c20ad6a294aef)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c11c20ad6a294aef)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c11c20ad6a294aef)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c11c20ad6a294aef)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c11c20ad6a294aef)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c11c20ad6a294aef)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c11c20ad6a294aef)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c11c20ad6a294aef)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c11c20ad6a294aef)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c11c20ad6a294aef)]
    fn reference_c11c20ad6a294aef(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c11c20ad6a294aef"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eb2f1fe03117590d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EB2F1FE03117590D,
        GROUP_NAME,
        "count_rust_get_head_eb2f1fe03117590d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eb2f1fe03117590d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eb2f1fe03117590d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eb2f1fe03117590d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eb2f1fe03117590d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eb2f1fe03117590d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eb2f1fe03117590d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eb2f1fe03117590d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eb2f1fe03117590d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eb2f1fe03117590d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eb2f1fe03117590d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eb2f1fe03117590d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eb2f1fe03117590d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eb2f1fe03117590d)]
    fn rust_eb2f1fe03117590d(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eb2f1fe03117590d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eb2f1fe03117590d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EB2F1FE03117590D,
        GROUP_NAME,
        "count_rust_get_head_eb2f1fe03117590d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eb2f1fe03117590d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eb2f1fe03117590d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eb2f1fe03117590d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eb2f1fe03117590d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eb2f1fe03117590d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eb2f1fe03117590d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eb2f1fe03117590d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eb2f1fe03117590d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eb2f1fe03117590d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eb2f1fe03117590d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eb2f1fe03117590d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eb2f1fe03117590d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eb2f1fe03117590d)]
    fn reference_eb2f1fe03117590d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eb2f1fe03117590d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_16caf108f817ad91(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_16CAF108F817AD91,
        GROUP_NAME,
        "count_javascript_asset_webassembly_b_16caf108f817ad91"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_16caf108f817ad91)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_16caf108f817ad91)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_16caf108f817ad91)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_16caf108f817ad91)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_16caf108f817ad91)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_16caf108f817ad91)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_16caf108f817ad91)]
    #[bench::zero_run(args = (7usize), setup = setup_native_16caf108f817ad91)]
    #[bench::space_run(args = (8usize), setup = setup_native_16caf108f817ad91)]
    #[bench::newline_run(args = (9usize), setup = setup_native_16caf108f817ad91)]
    #[bench::alternating(args = (10usize), setup = setup_native_16caf108f817ad91)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_16caf108f817ad91)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_16caf108f817ad91)]
    fn native_16caf108f817ad91(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_16caf108f817ad91"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_16caf108f817ad91(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_16CAF108F817AD91,
        GROUP_NAME,
        "count_rust_asset_webassembly_b_16caf108f817ad91"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_16caf108f817ad91)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_16caf108f817ad91)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_16caf108f817ad91)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_16caf108f817ad91)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_16caf108f817ad91)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_16caf108f817ad91)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_16caf108f817ad91)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_16caf108f817ad91)]
    #[bench::space_run(args = (8usize), setup = setup_rust_16caf108f817ad91)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_16caf108f817ad91)]
    #[bench::alternating(args = (10usize), setup = setup_rust_16caf108f817ad91)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_16caf108f817ad91)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_16caf108f817ad91)]
    fn rust_16caf108f817ad91(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_16caf108f817ad91"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_16caf108f817ad91(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_16CAF108F817AD91,
        GROUP_NAME,
        "count_rust_asset_webassembly_b_16caf108f817ad91"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_16caf108f817ad91)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_16caf108f817ad91)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_16caf108f817ad91)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_16caf108f817ad91)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_16caf108f817ad91)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_16caf108f817ad91)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_16caf108f817ad91)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_16caf108f817ad91)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_16caf108f817ad91)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_16caf108f817ad91)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_16caf108f817ad91)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_16caf108f817ad91)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_16caf108f817ad91)]
    fn reference_16caf108f817ad91(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_16caf108f817ad91"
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
                criterion::BenchmarkId::new(RUST_C9B5C05B4B1E9117.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c9b5c05b4b1e9117(regime);
                    bencher.iter(|| rust_c9b5c05b4b1e9117(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C9B5C05B4B1E9117.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c9b5c05b4b1e9117(regime);
                    bencher.iter(|| reference_c9b5c05b4b1e9117(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FDBCE5A4B8F03476.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fdbce5a4b8f03476(regime);
                    bencher.iter(|| rust_fdbce5a4b8f03476(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FDBCE5A4B8F03476.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fdbce5a4b8f03476(regime);
                    bencher.iter(|| reference_fdbce5a4b8f03476(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9BE59A747EBBBEEA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9be59a747ebbbeea(regime);
                    bencher.iter(|| rust_9be59a747ebbbeea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9BE59A747EBBBEEA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9be59a747ebbbeea(regime);
                    bencher.iter(|| reference_9be59a747ebbbeea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_53DD326C2ABA420C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_53dd326c2aba420c(regime);
                    bencher.iter(|| rust_53dd326c2aba420c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_53DD326C2ABA420C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_53dd326c2aba420c(regime);
                    bencher.iter(|| reference_53dd326c2aba420c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F26947C96977ED4D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f26947c96977ed4d(regime);
                    bencher.iter(|| rust_f26947c96977ed4d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F26947C96977ED4D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f26947c96977ed4d(regime);
                    bencher.iter(|| reference_f26947c96977ed4d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_811ECA0E2AECDDFA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_811eca0e2aecddfa(regime);
                    bencher.iter(|| rust_811eca0e2aecddfa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_811ECA0E2AECDDFA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_811eca0e2aecddfa(regime);
                    bencher.iter(|| reference_811eca0e2aecddfa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A7788BCD1F430977.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a7788bcd1f430977(regime);
                    bencher.iter(|| rust_a7788bcd1f430977(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A7788BCD1F430977.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a7788bcd1f430977(regime);
                    bencher.iter(|| reference_a7788bcd1f430977(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9F34D61F10239B2E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9f34d61f10239b2e(regime);
                    bencher.iter(|| rust_9f34d61f10239b2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9F34D61F10239B2E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9f34d61f10239b2e(regime);
                    bencher.iter(|| reference_9f34d61f10239b2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_954D3DCE4F22C55A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_954d3dce4f22c55a(regime);
                    bencher.iter(|| rust_954d3dce4f22c55a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_954D3DCE4F22C55A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_954d3dce4f22c55a(regime);
                    bencher.iter(|| reference_954d3dce4f22c55a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8DF2272D7750BDF3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8df2272d7750bdf3(regime);
                    bencher.iter(|| rust_8df2272d7750bdf3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8DF2272D7750BDF3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8df2272d7750bdf3(regime);
                    bencher.iter(|| reference_8df2272d7750bdf3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_039160E1FD7EC05E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_039160e1fd7ec05e(regime);
                    bencher.iter(|| rust_039160e1fd7ec05e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_039160E1FD7EC05E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_039160e1fd7ec05e(regime);
                    bencher.iter(|| reference_039160e1fd7ec05e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B42630C41C3BEF91.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b42630c41c3bef91(regime);
                    bencher.iter(|| rust_b42630c41c3bef91(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B42630C41C3BEF91.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b42630c41c3bef91(regime);
                    bencher.iter(|| reference_b42630c41c3bef91(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_43A0C43A7756F62E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_43a0c43a7756f62e(regime);
                    bencher.iter(|| rust_43a0c43a7756f62e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_43A0C43A7756F62E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_43a0c43a7756f62e(regime);
                    bencher.iter(|| reference_43a0c43a7756f62e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0E1FF3AFBC2FFAE9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0e1ff3afbc2ffae9(regime);
                    bencher.iter(|| rust_0e1ff3afbc2ffae9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0E1FF3AFBC2FFAE9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0e1ff3afbc2ffae9(regime);
                    bencher.iter(|| reference_0e1ff3afbc2ffae9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CB23187FAD2A10A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cb23187fad2a10a4(regime);
                    bencher.iter(|| rust_cb23187fad2a10a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CB23187FAD2A10A4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cb23187fad2a10a4(regime);
                    bencher.iter(|| reference_cb23187fad2a10a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_583E31D21CA4F75C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_583e31d21ca4f75c(regime);
                    bencher.iter(|| rust_583e31d21ca4f75c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_583E31D21CA4F75C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_583e31d21ca4f75c(regime);
                    bencher.iter(|| reference_583e31d21ca4f75c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_79DAE2A37124B859.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_79dae2a37124b859(regime);
                    bencher.iter(|| rust_79dae2a37124b859(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_79DAE2A37124B859.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_79dae2a37124b859(regime);
                    bencher.iter(|| reference_79dae2a37124b859(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C5373E16EA843646.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c5373e16ea843646(regime);
                    bencher.iter(|| rust_c5373e16ea843646(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C5373E16EA843646.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c5373e16ea843646(regime);
                    bencher.iter(|| reference_c5373e16ea843646(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_342C972A4E6E48CD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_342c972a4e6e48cd(regime);
                    bencher.iter(|| rust_342c972a4e6e48cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_342C972A4E6E48CD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_342c972a4e6e48cd(regime);
                    bencher.iter(|| reference_342c972a4e6e48cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_426DF4649F901BC9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_426df4649f901bc9(regime);
                    bencher.iter(|| rust_426df4649f901bc9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_426DF4649F901BC9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_426df4649f901bc9(regime);
                    bencher.iter(|| reference_426df4649f901bc9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_43CB73A826EC32C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_43cb73a826ec32c6(regime);
                    bencher.iter(|| rust_43cb73a826ec32c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_43CB73A826EC32C6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_43cb73a826ec32c6(regime);
                    bencher.iter(|| reference_43cb73a826ec32c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_43DEA9364C731E8B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_43dea9364c731e8b(regime);
                    bencher.iter(|| rust_43dea9364c731e8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_43DEA9364C731E8B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_43dea9364c731e8b(regime);
                    bencher.iter(|| reference_43dea9364c731e8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5FA54FDC8B79FFCD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5fa54fdc8b79ffcd(regime);
                    bencher.iter(|| rust_5fa54fdc8b79ffcd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5FA54FDC8B79FFCD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5fa54fdc8b79ffcd(regime);
                    bencher.iter(|| reference_5fa54fdc8b79ffcd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_668B351405819463.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_668b351405819463(regime);
                    bencher.iter(|| rust_668b351405819463(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_668B351405819463.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_668b351405819463(regime);
                    bencher.iter(|| reference_668b351405819463(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6D1C332D85341018.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6d1c332d85341018(regime);
                    bencher.iter(|| rust_6d1c332d85341018(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6D1C332D85341018.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6d1c332d85341018(regime);
                    bencher.iter(|| reference_6d1c332d85341018(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_703049074B8FC7CD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_703049074b8fc7cd(regime);
                    bencher.iter(|| rust_703049074b8fc7cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_703049074B8FC7CD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_703049074b8fc7cd(regime);
                    bencher.iter(|| reference_703049074b8fc7cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_77241F9FF0CE2CC5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_77241f9ff0ce2cc5(regime);
                    bencher.iter(|| rust_77241f9ff0ce2cc5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_77241F9FF0CE2CC5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_77241f9ff0ce2cc5(regime);
                    bencher.iter(|| reference_77241f9ff0ce2cc5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_901BAEADF6C29AC9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_901baeadf6c29ac9(regime);
                    bencher.iter(|| rust_901baeadf6c29ac9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_901BAEADF6C29AC9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_901baeadf6c29ac9(regime);
                    bencher.iter(|| reference_901baeadf6c29ac9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9E0218D44F3E9498.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9e0218d44f3e9498(regime);
                    bencher.iter(|| rust_9e0218d44f3e9498(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9E0218D44F3E9498.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9e0218d44f3e9498(regime);
                    bencher.iter(|| reference_9e0218d44f3e9498(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C11C20AD6A294AEF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c11c20ad6a294aef(regime);
                    bencher.iter(|| rust_c11c20ad6a294aef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C11C20AD6A294AEF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c11c20ad6a294aef(regime);
                    bencher.iter(|| reference_c11c20ad6a294aef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EB2F1FE03117590D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eb2f1fe03117590d(regime);
                    bencher.iter(|| rust_eb2f1fe03117590d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EB2F1FE03117590D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eb2f1fe03117590d(regime);
                    bencher.iter(|| reference_eb2f1fe03117590d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_16CAF108F817AD91.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_16caf108f817ad91(regime);
                    bencher.iter(|| native_16caf108f817ad91(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_16CAF108F817AD91.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_16caf108f817ad91(regime);
                    bencher.iter(|| rust_16caf108f817ad91(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_16CAF108F817AD91.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_16caf108f817ad91(regime);
                    bencher.iter(|| reference_16caf108f817ad91(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_C9B5C05B4B1E9117 , REFERENCE_C9B5C05B4B1E9117 , RUST_FDBCE5A4B8F03476 , REFERENCE_FDBCE5A4B8F03476 , RUST_9BE59A747EBBBEEA , REFERENCE_9BE59A747EBBBEEA , RUST_53DD326C2ABA420C , REFERENCE_53DD326C2ABA420C , RUST_F26947C96977ED4D , REFERENCE_F26947C96977ED4D , RUST_811ECA0E2AECDDFA , REFERENCE_811ECA0E2AECDDFA , RUST_A7788BCD1F430977 , REFERENCE_A7788BCD1F430977 , RUST_9F34D61F10239B2E , REFERENCE_9F34D61F10239B2E , RUST_954D3DCE4F22C55A , REFERENCE_954D3DCE4F22C55A , RUST_8DF2272D7750BDF3 , REFERENCE_8DF2272D7750BDF3 , RUST_039160E1FD7EC05E , REFERENCE_039160E1FD7EC05E , RUST_B42630C41C3BEF91 , REFERENCE_B42630C41C3BEF91 , RUST_43A0C43A7756F62E , REFERENCE_43A0C43A7756F62E , RUST_0E1FF3AFBC2FFAE9 , REFERENCE_0E1FF3AFBC2FFAE9 , RUST_CB23187FAD2A10A4 , REFERENCE_CB23187FAD2A10A4 , RUST_583E31D21CA4F75C , REFERENCE_583E31D21CA4F75C , RUST_79DAE2A37124B859 , REFERENCE_79DAE2A37124B859 , RUST_C5373E16EA843646 , REFERENCE_C5373E16EA843646 , RUST_342C972A4E6E48CD , REFERENCE_342C972A4E6E48CD , RUST_426DF4649F901BC9 , REFERENCE_426DF4649F901BC9 , RUST_43CB73A826EC32C6 , REFERENCE_43CB73A826EC32C6 , RUST_43DEA9364C731E8B , REFERENCE_43DEA9364C731E8B , RUST_5FA54FDC8B79FFCD , REFERENCE_5FA54FDC8B79FFCD , RUST_668B351405819463 , REFERENCE_668B351405819463 , RUST_6D1C332D85341018 , REFERENCE_6D1C332D85341018 , RUST_703049074B8FC7CD , REFERENCE_703049074B8FC7CD , RUST_77241F9FF0CE2CC5 , REFERENCE_77241F9FF0CE2CC5 , RUST_901BAEADF6C29AC9 , REFERENCE_901BAEADF6C29AC9 , RUST_9E0218D44F3E9498 , REFERENCE_9E0218D44F3E9498 , RUST_C11C20AD6A294AEF , REFERENCE_C11C20AD6A294AEF , RUST_EB2F1FE03117590D , REFERENCE_EB2F1FE03117590D , NATIVE_16CAF108F817AD91 , RUST_16CAF108F817AD91 , REFERENCE_16CAF108F817AD91] , } , } ,);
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
