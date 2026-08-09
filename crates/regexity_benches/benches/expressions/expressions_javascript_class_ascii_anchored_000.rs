//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_class_ascii_anchored_000";
regexity::regex!(Native0, "^([A-Za-z]:)", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^([A-Za-z]:)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^([A-Z]):\\/", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^([A-Z]):\\/", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^[/@_]", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^[/@_]", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^[\\\\'\"?]", dialect = JavaScript);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^[\\\\'\"?]", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^[0-7]", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^[0-7]", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^[0-9]", dialect = JavaScript);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^[0-9]", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^[a-zA-Z\\/0-9]", dialect = JavaScript);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^[a-zA-Z\\/0-9]", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^[()}<>$|&; \\t\"']", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^[()}<>$|&; \\t\"']", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^[._]", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^[._]", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^[a-z0-9_$]", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^[a-z0-9_$]", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^[iu]", dialect = JavaScript);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^[iu]", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^[a-zA-Z0-9_]", dialect = JavaScript);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^[a-zA-Z0-9_]", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^[+-]", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^[+-]", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^[a-zA-Z]", dialect = JavaScript);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^[a-zA-Z]", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^[a-z]", dialect = JavaScript);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^[a-z]", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^[ \\t\\n\\r]", dialect = JavaScript);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^[ \\t\\n\\r]", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^[._-]", dialect = JavaScript);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^[._-]", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^[$@*?#a-zA-Z0-9_\\-]", dialect = JavaScript);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^[$@*?#a-zA-Z0-9_\\-]", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^[Ee]", dialect = JavaScript);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^[Ee]", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^[0-9a-fA-f]", dialect = JavaScript);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^[0-9a-fA-f]", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^[0-9a-fA-F]", dialect = JavaScript);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^[0-9a-fA-F]", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^[A-Z]", dialect = JavaScript);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^[A-Z]", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^[\\n ]", dialect = JavaScript);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^[\\n ]", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^[\\\\$\"`]", dialect = JavaScript);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^[\\\\$\"`]", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^[/\\\\]", dialect = JavaScript);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^[/\\\\]", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^[ \\t]", dialect = JavaScript);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^[ \\t]", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^[&*\\],?!>|@\"'#%]", dialect = JavaScript);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^[&*\\],?!>|@\"'#%]", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^[<>&; \\t\"']", dialect = JavaScript);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^[<>&; \\t\"']", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^[aeiou]", dialect = JavaScript);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^[aeiou]", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^[nf]$", dialect = JavaScript);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^[nf]$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^[a-zA-Z0-9_-]$", dialect = JavaScript);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^[a-zA-Z0-9_-]$", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^[{*]$", dialect = JavaScript);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^[{*]$", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 9709usize,
        id: "b107c36b966790ba",
        pattern: "^([A-Za-z]:)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/jest-resolve/src/nodeModulesPaths.ts",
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
        index: 9703usize,
        id: "5779d967105f8481",
        pattern: "^([A-Z]):\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/utils.ts",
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
        index: 11013usize,
        id: "12cead6348df25ed",
        pattern: "^[/@_]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/config/lib/set-envs.js",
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
        index: 11244usize,
        id: "16f3c5a6f9d7b7c3",
        pattern: "^[\\\\'\"?]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-parsers/sources/grammars/shell.js",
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
        index: 11016usize,
        id: "2c8d11559a83aa61",
        pattern: "^[0-7]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-parsers/sources/grammars/shell.js",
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
        index: 11038usize,
        id: "2caf0d559aa089fb",
        pattern: "^[0-9]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/phases/scope.js",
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
        index: 11546usize,
        id: "313a809f20ab257e",
        pattern: "^[a-zA-Z\\/0-9]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-parsers/sources/grammars/syml.js",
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
        index: 10954usize,
        id: "366c97e755e68537",
        pattern: "^[()}<>$|&; \\t\"']",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-parsers/sources/grammars/shell.js",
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
        index: 11012usize,
        id: "36be720454799bd0",
        pattern: "^[._]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/create-vite/src/index.ts",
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
        index: 11470usize,
        id: "4228bd114b247216",
        pattern: "^[a-z0-9_$]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/optimize/MangleExportsPlugin.js",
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
        index: 11676usize,
        id: "485151033c3bb937",
        pattern: "^[iu]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/renderers/webgl-fallback/nodes/GLSLNodeBuilder.js",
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
        index: 11538usize,
        id: "59884adc90106494",
        pattern: "^[a-zA-Z0-9_]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-parsers/sources/grammars/shell.js",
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
        index: 10961usize,
        id: "61e503046cded771",
        pattern: "^[+-]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/html/syntax.js",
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
        index: 11550usize,
        id: "6895558be4a15b09",
        pattern: "^[a-zA-Z]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/arborist/lib/yarn-lock.js",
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
        index: 11612usize,
        id: "760c2ac2cd9229f9",
        pattern: "^[a-z]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jquery/jquery/blob/71c0dd14927c41d1aab5ce5ef2687d7808a4186b/src/css/isAutoPx.js",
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
        index: 10911usize,
        id: "79937dfe31bd0411",
        pattern: "^[ \\t\\n\\r]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-parsers/sources/grammars/syml.js",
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
        index: 11011usize,
        id: "7dbb4a5b8960fe87",
        pattern: "^[._-]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/lib/commands/link.js",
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
        index: 10947usize,
        id: "7f866db2f2bd3945",
        pattern: "^[$@*?#a-zA-Z0-9_\\-]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-parsers/sources/grammars/shell.js",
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
        index: 11218usize,
        id: "8297d503eeeea5f3",
        pattern: "^[Ee]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-parsers/sources/grammars/shell.js",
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
        index: 11092usize,
        id: "98ac5e14b060ee5b",
        pattern: "^[0-9a-fA-f]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-parsers/sources/grammars/shell.js",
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
        index: 11082usize,
        id: "99191e14b0bd537b",
        pattern: "^[0-9a-fA-F]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-parsers/sources/grammars/syml.js",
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
        index: 11153usize,
        id: "a02d2bcecea5cbf9",
        pattern: "^[A-Z]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-js/embed/css.js",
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
        index: 11255usize,
        id: "aea910e5a807019f",
        pattern: "^[\\n ]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-markdown/print/mdast.js",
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
        index: 11243usize,
        id: "b8161baf5108a743",
        pattern: "^[\\\\$\"`]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-parsers/sources/grammars/shell.js",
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
        index: 11014usize,
        id: "edea49633356fb6a",
        pattern: "^[/\\\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/rollup/rollup/blob/34b8b924c815ec9413d7821f6fd54cc615584a51/src/Chunk.ts",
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
        index: 10914usize,
        id: "eee3b7d25830cfcd",
        pattern: "^[ \\t]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-parsers/sources/grammars/shell.js",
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
        index: 10952usize,
        id: "ef78310420132e6f",
        pattern: "^[&*\\],?!>|@\"'#%]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/yaml.ts",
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
        index: 11137usize,
        id: "ef9d9bf980a6b125",
        pattern: "^[<>&; \\t\"']",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-parsers/sources/grammars/shell.js",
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
        index: 11667usize,
        id: "fc6420656b30b4aa",
        pattern: "^[aeiou]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/phases/patterns.js",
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
        index: 11678usize,
        id: "1024e0489208c5bb",
        pattern: "^[nf]$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/manual/resources/tools/geo-picking/shapefile.js",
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
        index: 11528usize,
        id: "32d4db33ee6c2a2d",
        pattern: "^[a-zA-Z0-9_-]$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/print/index.js",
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
        index: 11685usize,
        id: "5007b0f4e1a75806",
        pattern: "^[{*]$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/keyword-spacing.js",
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
    fn setup_rust_b107c36b966790ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B107C36B966790BA,
        GROUP_NAME,
        "count_rust_a_za_z_b107c36b966790ba"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b107c36b966790ba)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b107c36b966790ba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b107c36b966790ba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b107c36b966790ba)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b107c36b966790ba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b107c36b966790ba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b107c36b966790ba)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b107c36b966790ba)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b107c36b966790ba)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b107c36b966790ba)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b107c36b966790ba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b107c36b966790ba)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b107c36b966790ba)]
    fn rust_b107c36b966790ba(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b107c36b966790ba"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b107c36b966790ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B107C36B966790BA,
        GROUP_NAME,
        "count_rust_a_za_z_b107c36b966790ba"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b107c36b966790ba)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b107c36b966790ba)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b107c36b966790ba)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b107c36b966790ba)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b107c36b966790ba)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b107c36b966790ba)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b107c36b966790ba)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b107c36b966790ba)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b107c36b966790ba)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b107c36b966790ba)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b107c36b966790ba)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b107c36b966790ba)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b107c36b966790ba)]
    fn reference_b107c36b966790ba(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b107c36b966790ba"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5779d967105f8481(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_5779D967105F8481, GROUP_NAME, "count_rust_a_z_5779d967105f8481")]
    #[bench::empty(args = (0usize), setup = setup_rust_5779d967105f8481)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5779d967105f8481)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5779d967105f8481)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5779d967105f8481)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5779d967105f8481)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5779d967105f8481)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5779d967105f8481)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5779d967105f8481)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5779d967105f8481)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5779d967105f8481)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5779d967105f8481)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5779d967105f8481)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5779d967105f8481)]
    fn rust_5779d967105f8481(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5779d967105f8481"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5779d967105f8481(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5779D967105F8481,
        GROUP_NAME,
        "count_rust_a_z_5779d967105f8481"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5779d967105f8481)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5779d967105f8481)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5779d967105f8481)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5779d967105f8481)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5779d967105f8481)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5779d967105f8481)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5779d967105f8481)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5779d967105f8481)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5779d967105f8481)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5779d967105f8481)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5779d967105f8481)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5779d967105f8481)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5779d967105f8481)]
    fn reference_5779d967105f8481(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5779d967105f8481"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_12cead6348df25ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_12CEAD6348DF25ED,
        GROUP_NAME,
        "count_rust_pattern_12cead6348df25ed"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_12cead6348df25ed)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_12cead6348df25ed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_12cead6348df25ed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_12cead6348df25ed)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_12cead6348df25ed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_12cead6348df25ed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_12cead6348df25ed)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_12cead6348df25ed)]
    #[bench::space_run(args = (8usize), setup = setup_rust_12cead6348df25ed)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_12cead6348df25ed)]
    #[bench::alternating(args = (10usize), setup = setup_rust_12cead6348df25ed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_12cead6348df25ed)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_12cead6348df25ed)]
    fn rust_12cead6348df25ed(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_12cead6348df25ed"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_12cead6348df25ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_12CEAD6348DF25ED,
        GROUP_NAME,
        "count_rust_pattern_12cead6348df25ed"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_12cead6348df25ed)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_12cead6348df25ed)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_12cead6348df25ed)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_12cead6348df25ed)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_12cead6348df25ed)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_12cead6348df25ed)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_12cead6348df25ed)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_12cead6348df25ed)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_12cead6348df25ed)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_12cead6348df25ed)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_12cead6348df25ed)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_12cead6348df25ed)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_12cead6348df25ed)]
    fn reference_12cead6348df25ed(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_12cead6348df25ed"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_16f3c5a6f9d7b7c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_16F3C5A6F9D7B7C3,
        GROUP_NAME,
        "count_rust_pattern_16f3c5a6f9d7b7c3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_16f3c5a6f9d7b7c3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_16f3c5a6f9d7b7c3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_16f3c5a6f9d7b7c3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_16f3c5a6f9d7b7c3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_16f3c5a6f9d7b7c3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_16f3c5a6f9d7b7c3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_16f3c5a6f9d7b7c3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_16f3c5a6f9d7b7c3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_16f3c5a6f9d7b7c3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_16f3c5a6f9d7b7c3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_16f3c5a6f9d7b7c3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_16f3c5a6f9d7b7c3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_16f3c5a6f9d7b7c3)]
    fn rust_16f3c5a6f9d7b7c3(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_16f3c5a6f9d7b7c3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_16f3c5a6f9d7b7c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_16F3C5A6F9D7B7C3,
        GROUP_NAME,
        "count_rust_pattern_16f3c5a6f9d7b7c3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_16f3c5a6f9d7b7c3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_16f3c5a6f9d7b7c3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_16f3c5a6f9d7b7c3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_16f3c5a6f9d7b7c3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_16f3c5a6f9d7b7c3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_16f3c5a6f9d7b7c3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_16f3c5a6f9d7b7c3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_16f3c5a6f9d7b7c3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_16f3c5a6f9d7b7c3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_16f3c5a6f9d7b7c3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_16f3c5a6f9d7b7c3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_16f3c5a6f9d7b7c3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_16f3c5a6f9d7b7c3)]
    fn reference_16f3c5a6f9d7b7c3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_16f3c5a6f9d7b7c3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2c8d11559a83aa61(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2C8D11559A83AA61, GROUP_NAME, "count_rust_0_7_2c8d11559a83aa61")]
    #[bench::empty(args = (0usize), setup = setup_rust_2c8d11559a83aa61)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2c8d11559a83aa61)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2c8d11559a83aa61)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2c8d11559a83aa61)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2c8d11559a83aa61)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2c8d11559a83aa61)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2c8d11559a83aa61)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2c8d11559a83aa61)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2c8d11559a83aa61)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2c8d11559a83aa61)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2c8d11559a83aa61)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2c8d11559a83aa61)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2c8d11559a83aa61)]
    fn rust_2c8d11559a83aa61(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2c8d11559a83aa61"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2c8d11559a83aa61(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2C8D11559A83AA61,
        GROUP_NAME,
        "count_rust_0_7_2c8d11559a83aa61"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2c8d11559a83aa61)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2c8d11559a83aa61)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2c8d11559a83aa61)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2c8d11559a83aa61)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2c8d11559a83aa61)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2c8d11559a83aa61)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2c8d11559a83aa61)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2c8d11559a83aa61)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2c8d11559a83aa61)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2c8d11559a83aa61)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2c8d11559a83aa61)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2c8d11559a83aa61)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2c8d11559a83aa61)]
    fn reference_2c8d11559a83aa61(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2c8d11559a83aa61"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2caf0d559aa089fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2CAF0D559AA089FB, GROUP_NAME, "count_rust_0_9_2caf0d559aa089fb")]
    #[bench::empty(args = (0usize), setup = setup_rust_2caf0d559aa089fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2caf0d559aa089fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2caf0d559aa089fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2caf0d559aa089fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2caf0d559aa089fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2caf0d559aa089fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2caf0d559aa089fb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2caf0d559aa089fb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2caf0d559aa089fb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2caf0d559aa089fb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2caf0d559aa089fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2caf0d559aa089fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2caf0d559aa089fb)]
    fn rust_2caf0d559aa089fb(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2caf0d559aa089fb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2caf0d559aa089fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2CAF0D559AA089FB,
        GROUP_NAME,
        "count_rust_0_9_2caf0d559aa089fb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2caf0d559aa089fb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2caf0d559aa089fb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2caf0d559aa089fb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2caf0d559aa089fb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2caf0d559aa089fb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2caf0d559aa089fb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2caf0d559aa089fb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2caf0d559aa089fb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2caf0d559aa089fb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2caf0d559aa089fb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2caf0d559aa089fb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2caf0d559aa089fb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2caf0d559aa089fb)]
    fn reference_2caf0d559aa089fb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2caf0d559aa089fb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_313a809f20ab257e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_313A809F20AB257E,
        GROUP_NAME,
        "count_rust_a_za_z_0_313a809f20ab257e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_313a809f20ab257e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_313a809f20ab257e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_313a809f20ab257e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_313a809f20ab257e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_313a809f20ab257e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_313a809f20ab257e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_313a809f20ab257e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_313a809f20ab257e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_313a809f20ab257e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_313a809f20ab257e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_313a809f20ab257e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_313a809f20ab257e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_313a809f20ab257e)]
    fn rust_313a809f20ab257e(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_313a809f20ab257e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_313a809f20ab257e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_313A809F20AB257E,
        GROUP_NAME,
        "count_rust_a_za_z_0_313a809f20ab257e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_313a809f20ab257e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_313a809f20ab257e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_313a809f20ab257e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_313a809f20ab257e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_313a809f20ab257e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_313a809f20ab257e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_313a809f20ab257e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_313a809f20ab257e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_313a809f20ab257e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_313a809f20ab257e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_313a809f20ab257e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_313a809f20ab257e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_313a809f20ab257e)]
    fn reference_313a809f20ab257e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_313a809f20ab257e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_366c97e755e68537(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_366C97E755E68537, GROUP_NAME, "count_rust_t_366c97e755e68537")]
    #[bench::empty(args = (0usize), setup = setup_rust_366c97e755e68537)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_366c97e755e68537)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_366c97e755e68537)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_366c97e755e68537)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_366c97e755e68537)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_366c97e755e68537)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_366c97e755e68537)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_366c97e755e68537)]
    #[bench::space_run(args = (8usize), setup = setup_rust_366c97e755e68537)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_366c97e755e68537)]
    #[bench::alternating(args = (10usize), setup = setup_rust_366c97e755e68537)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_366c97e755e68537)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_366c97e755e68537)]
    fn rust_366c97e755e68537(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_366c97e755e68537"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_366c97e755e68537(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_366C97E755E68537,
        GROUP_NAME,
        "count_rust_t_366c97e755e68537"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_366c97e755e68537)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_366c97e755e68537)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_366c97e755e68537)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_366c97e755e68537)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_366c97e755e68537)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_366c97e755e68537)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_366c97e755e68537)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_366c97e755e68537)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_366c97e755e68537)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_366c97e755e68537)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_366c97e755e68537)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_366c97e755e68537)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_366c97e755e68537)]
    fn reference_366c97e755e68537(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_366c97e755e68537"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_36be720454799bd0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_36BE720454799BD0,
        GROUP_NAME,
        "count_rust_pattern_36be720454799bd0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_36be720454799bd0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_36be720454799bd0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_36be720454799bd0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_36be720454799bd0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_36be720454799bd0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_36be720454799bd0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_36be720454799bd0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_36be720454799bd0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_36be720454799bd0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_36be720454799bd0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_36be720454799bd0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_36be720454799bd0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_36be720454799bd0)]
    fn rust_36be720454799bd0(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_36be720454799bd0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_36be720454799bd0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_36BE720454799BD0,
        GROUP_NAME,
        "count_rust_pattern_36be720454799bd0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_36be720454799bd0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_36be720454799bd0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_36be720454799bd0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_36be720454799bd0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_36be720454799bd0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_36be720454799bd0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_36be720454799bd0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_36be720454799bd0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_36be720454799bd0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_36be720454799bd0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_36be720454799bd0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_36be720454799bd0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_36be720454799bd0)]
    fn reference_36be720454799bd0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_36be720454799bd0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4228bd114b247216(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4228BD114B247216,
        GROUP_NAME,
        "count_rust_a_z0_9_4228bd114b247216"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4228bd114b247216)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4228bd114b247216)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4228bd114b247216)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4228bd114b247216)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4228bd114b247216)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4228bd114b247216)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4228bd114b247216)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4228bd114b247216)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4228bd114b247216)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4228bd114b247216)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4228bd114b247216)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4228bd114b247216)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4228bd114b247216)]
    fn rust_4228bd114b247216(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4228bd114b247216"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4228bd114b247216(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4228BD114B247216,
        GROUP_NAME,
        "count_rust_a_z0_9_4228bd114b247216"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4228bd114b247216)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4228bd114b247216)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4228bd114b247216)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4228bd114b247216)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4228bd114b247216)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4228bd114b247216)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4228bd114b247216)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4228bd114b247216)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4228bd114b247216)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4228bd114b247216)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4228bd114b247216)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4228bd114b247216)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4228bd114b247216)]
    fn reference_4228bd114b247216(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4228bd114b247216"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_485151033c3bb937(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_485151033C3BB937, GROUP_NAME, "count_rust_iu_485151033c3bb937")]
    #[bench::empty(args = (0usize), setup = setup_rust_485151033c3bb937)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_485151033c3bb937)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_485151033c3bb937)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_485151033c3bb937)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_485151033c3bb937)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_485151033c3bb937)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_485151033c3bb937)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_485151033c3bb937)]
    #[bench::space_run(args = (8usize), setup = setup_rust_485151033c3bb937)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_485151033c3bb937)]
    #[bench::alternating(args = (10usize), setup = setup_rust_485151033c3bb937)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_485151033c3bb937)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_485151033c3bb937)]
    fn rust_485151033c3bb937(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_485151033c3bb937"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_485151033c3bb937(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_485151033C3BB937,
        GROUP_NAME,
        "count_rust_iu_485151033c3bb937"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_485151033c3bb937)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_485151033c3bb937)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_485151033c3bb937)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_485151033c3bb937)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_485151033c3bb937)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_485151033c3bb937)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_485151033c3bb937)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_485151033c3bb937)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_485151033c3bb937)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_485151033c3bb937)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_485151033c3bb937)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_485151033c3bb937)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_485151033c3bb937)]
    fn reference_485151033c3bb937(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_485151033c3bb937"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_59884adc90106494(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_59884ADC90106494,
        GROUP_NAME,
        "count_rust_a_za_z0_9_59884adc90106494"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_59884adc90106494)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_59884adc90106494)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_59884adc90106494)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_59884adc90106494)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_59884adc90106494)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_59884adc90106494)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_59884adc90106494)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_59884adc90106494)]
    #[bench::space_run(args = (8usize), setup = setup_rust_59884adc90106494)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_59884adc90106494)]
    #[bench::alternating(args = (10usize), setup = setup_rust_59884adc90106494)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_59884adc90106494)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_59884adc90106494)]
    fn rust_59884adc90106494(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_59884adc90106494"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_59884adc90106494(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_59884ADC90106494,
        GROUP_NAME,
        "count_rust_a_za_z0_9_59884adc90106494"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_59884adc90106494)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_59884adc90106494)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_59884adc90106494)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_59884adc90106494)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_59884adc90106494)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_59884adc90106494)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_59884adc90106494)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_59884adc90106494)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_59884adc90106494)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_59884adc90106494)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_59884adc90106494)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_59884adc90106494)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_59884adc90106494)]
    fn reference_59884adc90106494(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_59884adc90106494"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_61e503046cded771(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_61E503046CDED771,
        GROUP_NAME,
        "count_rust_pattern_61e503046cded771"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_61e503046cded771)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_61e503046cded771)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_61e503046cded771)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_61e503046cded771)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_61e503046cded771)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_61e503046cded771)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_61e503046cded771)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_61e503046cded771)]
    #[bench::space_run(args = (8usize), setup = setup_rust_61e503046cded771)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_61e503046cded771)]
    #[bench::alternating(args = (10usize), setup = setup_rust_61e503046cded771)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_61e503046cded771)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_61e503046cded771)]
    fn rust_61e503046cded771(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_61e503046cded771"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_61e503046cded771(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_61E503046CDED771,
        GROUP_NAME,
        "count_rust_pattern_61e503046cded771"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_61e503046cded771)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_61e503046cded771)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_61e503046cded771)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_61e503046cded771)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_61e503046cded771)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_61e503046cded771)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_61e503046cded771)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_61e503046cded771)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_61e503046cded771)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_61e503046cded771)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_61e503046cded771)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_61e503046cded771)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_61e503046cded771)]
    fn reference_61e503046cded771(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_61e503046cded771"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6895558be4a15b09(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6895558BE4A15B09,
        GROUP_NAME,
        "count_rust_a_za_z_6895558be4a15b09"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6895558be4a15b09)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6895558be4a15b09)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6895558be4a15b09)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6895558be4a15b09)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6895558be4a15b09)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6895558be4a15b09)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6895558be4a15b09)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6895558be4a15b09)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6895558be4a15b09)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6895558be4a15b09)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6895558be4a15b09)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6895558be4a15b09)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6895558be4a15b09)]
    fn rust_6895558be4a15b09(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6895558be4a15b09"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6895558be4a15b09(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6895558BE4A15B09,
        GROUP_NAME,
        "count_rust_a_za_z_6895558be4a15b09"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6895558be4a15b09)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6895558be4a15b09)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6895558be4a15b09)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6895558be4a15b09)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6895558be4a15b09)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6895558be4a15b09)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6895558be4a15b09)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6895558be4a15b09)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6895558be4a15b09)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6895558be4a15b09)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6895558be4a15b09)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6895558be4a15b09)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6895558be4a15b09)]
    fn reference_6895558be4a15b09(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6895558be4a15b09"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_760c2ac2cd9229f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_760C2AC2CD9229F9, GROUP_NAME, "count_rust_a_z_760c2ac2cd9229f9")]
    #[bench::empty(args = (0usize), setup = setup_rust_760c2ac2cd9229f9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_760c2ac2cd9229f9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_760c2ac2cd9229f9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_760c2ac2cd9229f9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_760c2ac2cd9229f9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_760c2ac2cd9229f9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_760c2ac2cd9229f9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_760c2ac2cd9229f9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_760c2ac2cd9229f9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_760c2ac2cd9229f9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_760c2ac2cd9229f9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_760c2ac2cd9229f9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_760c2ac2cd9229f9)]
    fn rust_760c2ac2cd9229f9(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_760c2ac2cd9229f9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_760c2ac2cd9229f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_760C2AC2CD9229F9,
        GROUP_NAME,
        "count_rust_a_z_760c2ac2cd9229f9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_760c2ac2cd9229f9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_760c2ac2cd9229f9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_760c2ac2cd9229f9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_760c2ac2cd9229f9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_760c2ac2cd9229f9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_760c2ac2cd9229f9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_760c2ac2cd9229f9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_760c2ac2cd9229f9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_760c2ac2cd9229f9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_760c2ac2cd9229f9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_760c2ac2cd9229f9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_760c2ac2cd9229f9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_760c2ac2cd9229f9)]
    fn reference_760c2ac2cd9229f9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_760c2ac2cd9229f9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_79937dfe31bd0411(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_79937DFE31BD0411, GROUP_NAME, "count_rust_t_n_r_79937dfe31bd0411")]
    #[bench::empty(args = (0usize), setup = setup_rust_79937dfe31bd0411)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_79937dfe31bd0411)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_79937dfe31bd0411)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_79937dfe31bd0411)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_79937dfe31bd0411)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_79937dfe31bd0411)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_79937dfe31bd0411)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_79937dfe31bd0411)]
    #[bench::space_run(args = (8usize), setup = setup_rust_79937dfe31bd0411)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_79937dfe31bd0411)]
    #[bench::alternating(args = (10usize), setup = setup_rust_79937dfe31bd0411)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_79937dfe31bd0411)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_79937dfe31bd0411)]
    fn rust_79937dfe31bd0411(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_79937dfe31bd0411"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_79937dfe31bd0411(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_79937DFE31BD0411,
        GROUP_NAME,
        "count_rust_t_n_r_79937dfe31bd0411"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_79937dfe31bd0411)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_79937dfe31bd0411)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_79937dfe31bd0411)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_79937dfe31bd0411)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_79937dfe31bd0411)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_79937dfe31bd0411)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_79937dfe31bd0411)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_79937dfe31bd0411)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_79937dfe31bd0411)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_79937dfe31bd0411)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_79937dfe31bd0411)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_79937dfe31bd0411)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_79937dfe31bd0411)]
    fn reference_79937dfe31bd0411(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_79937dfe31bd0411"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7dbb4a5b8960fe87(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7DBB4A5B8960FE87,
        GROUP_NAME,
        "count_rust_pattern_7dbb4a5b8960fe87"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7dbb4a5b8960fe87)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7dbb4a5b8960fe87)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7dbb4a5b8960fe87)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7dbb4a5b8960fe87)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7dbb4a5b8960fe87)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7dbb4a5b8960fe87)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7dbb4a5b8960fe87)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7dbb4a5b8960fe87)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7dbb4a5b8960fe87)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7dbb4a5b8960fe87)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7dbb4a5b8960fe87)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7dbb4a5b8960fe87)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7dbb4a5b8960fe87)]
    fn rust_7dbb4a5b8960fe87(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7dbb4a5b8960fe87"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7dbb4a5b8960fe87(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7DBB4A5B8960FE87,
        GROUP_NAME,
        "count_rust_pattern_7dbb4a5b8960fe87"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7dbb4a5b8960fe87)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7dbb4a5b8960fe87)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7dbb4a5b8960fe87)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7dbb4a5b8960fe87)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7dbb4a5b8960fe87)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7dbb4a5b8960fe87)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7dbb4a5b8960fe87)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7dbb4a5b8960fe87)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7dbb4a5b8960fe87)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7dbb4a5b8960fe87)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7dbb4a5b8960fe87)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7dbb4a5b8960fe87)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7dbb4a5b8960fe87)]
    fn reference_7dbb4a5b8960fe87(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7dbb4a5b8960fe87"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7f866db2f2bd3945(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7F866DB2F2BD3945,
        GROUP_NAME,
        "count_rust_a_za_z0_9_7f866db2f2bd3945"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7f866db2f2bd3945)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7f866db2f2bd3945)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7f866db2f2bd3945)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7f866db2f2bd3945)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7f866db2f2bd3945)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7f866db2f2bd3945)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7f866db2f2bd3945)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7f866db2f2bd3945)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7f866db2f2bd3945)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7f866db2f2bd3945)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7f866db2f2bd3945)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7f866db2f2bd3945)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7f866db2f2bd3945)]
    fn rust_7f866db2f2bd3945(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7f866db2f2bd3945"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7f866db2f2bd3945(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7F866DB2F2BD3945,
        GROUP_NAME,
        "count_rust_a_za_z0_9_7f866db2f2bd3945"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7f866db2f2bd3945)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7f866db2f2bd3945)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7f866db2f2bd3945)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7f866db2f2bd3945)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7f866db2f2bd3945)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7f866db2f2bd3945)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7f866db2f2bd3945)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7f866db2f2bd3945)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7f866db2f2bd3945)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7f866db2f2bd3945)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7f866db2f2bd3945)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7f866db2f2bd3945)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7f866db2f2bd3945)]
    fn reference_7f866db2f2bd3945(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7f866db2f2bd3945"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8297d503eeeea5f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8297D503EEEEA5F3, GROUP_NAME, "count_rust_ee_8297d503eeeea5f3")]
    #[bench::empty(args = (0usize), setup = setup_rust_8297d503eeeea5f3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8297d503eeeea5f3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8297d503eeeea5f3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8297d503eeeea5f3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8297d503eeeea5f3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8297d503eeeea5f3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8297d503eeeea5f3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8297d503eeeea5f3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8297d503eeeea5f3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8297d503eeeea5f3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8297d503eeeea5f3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8297d503eeeea5f3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8297d503eeeea5f3)]
    fn rust_8297d503eeeea5f3(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8297d503eeeea5f3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8297d503eeeea5f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8297D503EEEEA5F3,
        GROUP_NAME,
        "count_rust_ee_8297d503eeeea5f3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8297d503eeeea5f3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8297d503eeeea5f3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8297d503eeeea5f3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8297d503eeeea5f3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8297d503eeeea5f3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8297d503eeeea5f3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8297d503eeeea5f3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8297d503eeeea5f3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8297d503eeeea5f3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8297d503eeeea5f3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8297d503eeeea5f3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8297d503eeeea5f3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8297d503eeeea5f3)]
    fn reference_8297d503eeeea5f3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8297d503eeeea5f3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_98ac5e14b060ee5b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_98AC5E14B060EE5B,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_98ac5e14b060ee5b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_98ac5e14b060ee5b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_98ac5e14b060ee5b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_98ac5e14b060ee5b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_98ac5e14b060ee5b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_98ac5e14b060ee5b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_98ac5e14b060ee5b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_98ac5e14b060ee5b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_98ac5e14b060ee5b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_98ac5e14b060ee5b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_98ac5e14b060ee5b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_98ac5e14b060ee5b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_98ac5e14b060ee5b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_98ac5e14b060ee5b)]
    fn rust_98ac5e14b060ee5b(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_98ac5e14b060ee5b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_98ac5e14b060ee5b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_98AC5E14B060EE5B,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_98ac5e14b060ee5b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_98ac5e14b060ee5b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_98ac5e14b060ee5b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_98ac5e14b060ee5b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_98ac5e14b060ee5b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_98ac5e14b060ee5b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_98ac5e14b060ee5b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_98ac5e14b060ee5b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_98ac5e14b060ee5b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_98ac5e14b060ee5b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_98ac5e14b060ee5b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_98ac5e14b060ee5b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_98ac5e14b060ee5b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_98ac5e14b060ee5b)]
    fn reference_98ac5e14b060ee5b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_98ac5e14b060ee5b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_99191e14b0bd537b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_99191E14B0BD537B,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_99191e14b0bd537b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_99191e14b0bd537b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_99191e14b0bd537b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_99191e14b0bd537b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_99191e14b0bd537b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_99191e14b0bd537b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_99191e14b0bd537b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_99191e14b0bd537b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_99191e14b0bd537b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_99191e14b0bd537b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_99191e14b0bd537b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_99191e14b0bd537b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_99191e14b0bd537b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_99191e14b0bd537b)]
    fn rust_99191e14b0bd537b(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_99191e14b0bd537b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_99191e14b0bd537b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_99191E14B0BD537B,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_99191e14b0bd537b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_99191e14b0bd537b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_99191e14b0bd537b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_99191e14b0bd537b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_99191e14b0bd537b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_99191e14b0bd537b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_99191e14b0bd537b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_99191e14b0bd537b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_99191e14b0bd537b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_99191e14b0bd537b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_99191e14b0bd537b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_99191e14b0bd537b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_99191e14b0bd537b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_99191e14b0bd537b)]
    fn reference_99191e14b0bd537b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_99191e14b0bd537b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a02d2bcecea5cbf9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A02D2BCECEA5CBF9, GROUP_NAME, "count_rust_a_z_a02d2bcecea5cbf9")]
    #[bench::empty(args = (0usize), setup = setup_rust_a02d2bcecea5cbf9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a02d2bcecea5cbf9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a02d2bcecea5cbf9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a02d2bcecea5cbf9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a02d2bcecea5cbf9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a02d2bcecea5cbf9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a02d2bcecea5cbf9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a02d2bcecea5cbf9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a02d2bcecea5cbf9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a02d2bcecea5cbf9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a02d2bcecea5cbf9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a02d2bcecea5cbf9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a02d2bcecea5cbf9)]
    fn rust_a02d2bcecea5cbf9(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a02d2bcecea5cbf9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a02d2bcecea5cbf9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A02D2BCECEA5CBF9,
        GROUP_NAME,
        "count_rust_a_z_a02d2bcecea5cbf9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a02d2bcecea5cbf9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a02d2bcecea5cbf9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a02d2bcecea5cbf9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a02d2bcecea5cbf9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a02d2bcecea5cbf9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a02d2bcecea5cbf9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a02d2bcecea5cbf9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a02d2bcecea5cbf9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a02d2bcecea5cbf9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a02d2bcecea5cbf9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a02d2bcecea5cbf9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a02d2bcecea5cbf9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a02d2bcecea5cbf9)]
    fn reference_a02d2bcecea5cbf9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a02d2bcecea5cbf9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aea910e5a807019f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_AEA910E5A807019F, GROUP_NAME, "count_rust_n_aea910e5a807019f")]
    #[bench::empty(args = (0usize), setup = setup_rust_aea910e5a807019f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aea910e5a807019f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aea910e5a807019f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aea910e5a807019f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aea910e5a807019f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aea910e5a807019f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aea910e5a807019f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aea910e5a807019f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aea910e5a807019f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aea910e5a807019f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aea910e5a807019f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aea910e5a807019f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aea910e5a807019f)]
    fn rust_aea910e5a807019f(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aea910e5a807019f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aea910e5a807019f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AEA910E5A807019F,
        GROUP_NAME,
        "count_rust_n_aea910e5a807019f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aea910e5a807019f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aea910e5a807019f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aea910e5a807019f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aea910e5a807019f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aea910e5a807019f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aea910e5a807019f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aea910e5a807019f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aea910e5a807019f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aea910e5a807019f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aea910e5a807019f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aea910e5a807019f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aea910e5a807019f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aea910e5a807019f)]
    fn reference_aea910e5a807019f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aea910e5a807019f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b8161baf5108a743(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B8161BAF5108A743,
        GROUP_NAME,
        "count_rust_pattern_b8161baf5108a743"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b8161baf5108a743)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b8161baf5108a743)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b8161baf5108a743)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b8161baf5108a743)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b8161baf5108a743)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b8161baf5108a743)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b8161baf5108a743)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b8161baf5108a743)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b8161baf5108a743)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b8161baf5108a743)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b8161baf5108a743)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b8161baf5108a743)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b8161baf5108a743)]
    fn rust_b8161baf5108a743(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b8161baf5108a743"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b8161baf5108a743(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B8161BAF5108A743,
        GROUP_NAME,
        "count_rust_pattern_b8161baf5108a743"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b8161baf5108a743)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b8161baf5108a743)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b8161baf5108a743)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b8161baf5108a743)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b8161baf5108a743)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b8161baf5108a743)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b8161baf5108a743)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b8161baf5108a743)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b8161baf5108a743)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b8161baf5108a743)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b8161baf5108a743)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b8161baf5108a743)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b8161baf5108a743)]
    fn reference_b8161baf5108a743(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b8161baf5108a743"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_edea49633356fb6a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EDEA49633356FB6A,
        GROUP_NAME,
        "count_rust_pattern_edea49633356fb6a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_edea49633356fb6a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_edea49633356fb6a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_edea49633356fb6a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_edea49633356fb6a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_edea49633356fb6a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_edea49633356fb6a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_edea49633356fb6a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_edea49633356fb6a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_edea49633356fb6a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_edea49633356fb6a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_edea49633356fb6a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_edea49633356fb6a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_edea49633356fb6a)]
    fn rust_edea49633356fb6a(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_edea49633356fb6a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_edea49633356fb6a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EDEA49633356FB6A,
        GROUP_NAME,
        "count_rust_pattern_edea49633356fb6a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_edea49633356fb6a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_edea49633356fb6a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_edea49633356fb6a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_edea49633356fb6a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_edea49633356fb6a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_edea49633356fb6a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_edea49633356fb6a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_edea49633356fb6a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_edea49633356fb6a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_edea49633356fb6a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_edea49633356fb6a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_edea49633356fb6a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_edea49633356fb6a)]
    fn reference_edea49633356fb6a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_edea49633356fb6a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eee3b7d25830cfcd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_EEE3B7D25830CFCD, GROUP_NAME, "count_rust_t_eee3b7d25830cfcd")]
    #[bench::empty(args = (0usize), setup = setup_rust_eee3b7d25830cfcd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eee3b7d25830cfcd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eee3b7d25830cfcd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eee3b7d25830cfcd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eee3b7d25830cfcd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eee3b7d25830cfcd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eee3b7d25830cfcd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eee3b7d25830cfcd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eee3b7d25830cfcd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eee3b7d25830cfcd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eee3b7d25830cfcd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eee3b7d25830cfcd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eee3b7d25830cfcd)]
    fn rust_eee3b7d25830cfcd(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eee3b7d25830cfcd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eee3b7d25830cfcd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EEE3B7D25830CFCD,
        GROUP_NAME,
        "count_rust_t_eee3b7d25830cfcd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eee3b7d25830cfcd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eee3b7d25830cfcd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eee3b7d25830cfcd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eee3b7d25830cfcd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eee3b7d25830cfcd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eee3b7d25830cfcd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eee3b7d25830cfcd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eee3b7d25830cfcd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eee3b7d25830cfcd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eee3b7d25830cfcd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eee3b7d25830cfcd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eee3b7d25830cfcd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eee3b7d25830cfcd)]
    fn reference_eee3b7d25830cfcd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eee3b7d25830cfcd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ef78310420132e6f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EF78310420132E6F,
        GROUP_NAME,
        "count_rust_pattern_ef78310420132e6f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ef78310420132e6f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ef78310420132e6f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ef78310420132e6f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ef78310420132e6f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ef78310420132e6f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ef78310420132e6f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ef78310420132e6f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ef78310420132e6f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ef78310420132e6f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ef78310420132e6f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ef78310420132e6f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ef78310420132e6f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ef78310420132e6f)]
    fn rust_ef78310420132e6f(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ef78310420132e6f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ef78310420132e6f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EF78310420132E6F,
        GROUP_NAME,
        "count_rust_pattern_ef78310420132e6f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ef78310420132e6f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ef78310420132e6f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ef78310420132e6f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ef78310420132e6f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ef78310420132e6f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ef78310420132e6f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ef78310420132e6f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ef78310420132e6f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ef78310420132e6f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ef78310420132e6f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ef78310420132e6f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ef78310420132e6f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ef78310420132e6f)]
    fn reference_ef78310420132e6f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ef78310420132e6f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ef9d9bf980a6b125(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_EF9D9BF980A6B125, GROUP_NAME, "count_rust_t_ef9d9bf980a6b125")]
    #[bench::empty(args = (0usize), setup = setup_rust_ef9d9bf980a6b125)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ef9d9bf980a6b125)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ef9d9bf980a6b125)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ef9d9bf980a6b125)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ef9d9bf980a6b125)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ef9d9bf980a6b125)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ef9d9bf980a6b125)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ef9d9bf980a6b125)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ef9d9bf980a6b125)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ef9d9bf980a6b125)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ef9d9bf980a6b125)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ef9d9bf980a6b125)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ef9d9bf980a6b125)]
    fn rust_ef9d9bf980a6b125(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ef9d9bf980a6b125"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ef9d9bf980a6b125(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EF9D9BF980A6B125,
        GROUP_NAME,
        "count_rust_t_ef9d9bf980a6b125"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ef9d9bf980a6b125)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ef9d9bf980a6b125)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ef9d9bf980a6b125)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ef9d9bf980a6b125)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ef9d9bf980a6b125)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ef9d9bf980a6b125)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ef9d9bf980a6b125)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ef9d9bf980a6b125)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ef9d9bf980a6b125)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ef9d9bf980a6b125)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ef9d9bf980a6b125)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ef9d9bf980a6b125)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ef9d9bf980a6b125)]
    fn reference_ef9d9bf980a6b125(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ef9d9bf980a6b125"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fc6420656b30b4aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_FC6420656B30B4AA, GROUP_NAME, "count_rust_aeiou_fc6420656b30b4aa")]
    #[bench::empty(args = (0usize), setup = setup_rust_fc6420656b30b4aa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fc6420656b30b4aa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fc6420656b30b4aa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fc6420656b30b4aa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fc6420656b30b4aa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fc6420656b30b4aa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fc6420656b30b4aa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fc6420656b30b4aa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fc6420656b30b4aa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fc6420656b30b4aa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fc6420656b30b4aa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fc6420656b30b4aa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fc6420656b30b4aa)]
    fn rust_fc6420656b30b4aa(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fc6420656b30b4aa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fc6420656b30b4aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FC6420656B30B4AA,
        GROUP_NAME,
        "count_rust_aeiou_fc6420656b30b4aa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fc6420656b30b4aa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fc6420656b30b4aa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fc6420656b30b4aa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fc6420656b30b4aa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fc6420656b30b4aa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fc6420656b30b4aa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fc6420656b30b4aa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fc6420656b30b4aa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fc6420656b30b4aa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fc6420656b30b4aa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fc6420656b30b4aa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fc6420656b30b4aa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fc6420656b30b4aa)]
    fn reference_fc6420656b30b4aa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fc6420656b30b4aa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1024e0489208c5bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1024E0489208C5BB, GROUP_NAME, "count_rust_nf_1024e0489208c5bb")]
    #[bench::empty(args = (0usize), setup = setup_rust_1024e0489208c5bb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1024e0489208c5bb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1024e0489208c5bb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1024e0489208c5bb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1024e0489208c5bb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1024e0489208c5bb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1024e0489208c5bb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1024e0489208c5bb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1024e0489208c5bb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1024e0489208c5bb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1024e0489208c5bb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1024e0489208c5bb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1024e0489208c5bb)]
    fn rust_1024e0489208c5bb(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1024e0489208c5bb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1024e0489208c5bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1024E0489208C5BB,
        GROUP_NAME,
        "count_rust_nf_1024e0489208c5bb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1024e0489208c5bb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1024e0489208c5bb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1024e0489208c5bb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1024e0489208c5bb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1024e0489208c5bb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1024e0489208c5bb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1024e0489208c5bb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1024e0489208c5bb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1024e0489208c5bb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1024e0489208c5bb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1024e0489208c5bb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1024e0489208c5bb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1024e0489208c5bb)]
    fn reference_1024e0489208c5bb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1024e0489208c5bb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_32d4db33ee6c2a2d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_32D4DB33EE6C2A2D,
        GROUP_NAME,
        "count_rust_a_za_z0_9_32d4db33ee6c2a2d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_32d4db33ee6c2a2d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_32d4db33ee6c2a2d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_32d4db33ee6c2a2d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_32d4db33ee6c2a2d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_32d4db33ee6c2a2d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_32d4db33ee6c2a2d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_32d4db33ee6c2a2d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_32d4db33ee6c2a2d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_32d4db33ee6c2a2d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_32d4db33ee6c2a2d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_32d4db33ee6c2a2d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_32d4db33ee6c2a2d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_32d4db33ee6c2a2d)]
    fn rust_32d4db33ee6c2a2d(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_32d4db33ee6c2a2d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_32d4db33ee6c2a2d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_32D4DB33EE6C2A2D,
        GROUP_NAME,
        "count_rust_a_za_z0_9_32d4db33ee6c2a2d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_32d4db33ee6c2a2d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_32d4db33ee6c2a2d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_32d4db33ee6c2a2d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_32d4db33ee6c2a2d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_32d4db33ee6c2a2d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_32d4db33ee6c2a2d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_32d4db33ee6c2a2d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_32d4db33ee6c2a2d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_32d4db33ee6c2a2d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_32d4db33ee6c2a2d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_32d4db33ee6c2a2d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_32d4db33ee6c2a2d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_32d4db33ee6c2a2d)]
    fn reference_32d4db33ee6c2a2d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_32d4db33ee6c2a2d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5007b0f4e1a75806(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5007B0F4E1A75806,
        GROUP_NAME,
        "count_rust_pattern_5007b0f4e1a75806"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5007b0f4e1a75806)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5007b0f4e1a75806)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5007b0f4e1a75806)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5007b0f4e1a75806)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5007b0f4e1a75806)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5007b0f4e1a75806)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5007b0f4e1a75806)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5007b0f4e1a75806)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5007b0f4e1a75806)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5007b0f4e1a75806)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5007b0f4e1a75806)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5007b0f4e1a75806)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5007b0f4e1a75806)]
    fn rust_5007b0f4e1a75806(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5007b0f4e1a75806"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5007b0f4e1a75806(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5007B0F4E1A75806,
        GROUP_NAME,
        "count_rust_pattern_5007b0f4e1a75806"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5007b0f4e1a75806)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5007b0f4e1a75806)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5007b0f4e1a75806)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5007b0f4e1a75806)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5007b0f4e1a75806)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5007b0f4e1a75806)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5007b0f4e1a75806)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5007b0f4e1a75806)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5007b0f4e1a75806)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5007b0f4e1a75806)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5007b0f4e1a75806)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5007b0f4e1a75806)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5007b0f4e1a75806)]
    fn reference_5007b0f4e1a75806(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5007b0f4e1a75806"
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
                criterion::BenchmarkId::new(RUST_B107C36B966790BA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b107c36b966790ba(regime);
                    bencher.iter(|| rust_b107c36b966790ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B107C36B966790BA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b107c36b966790ba(regime);
                    bencher.iter(|| reference_b107c36b966790ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5779D967105F8481.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5779d967105f8481(regime);
                    bencher.iter(|| rust_5779d967105f8481(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5779D967105F8481.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5779d967105f8481(regime);
                    bencher.iter(|| reference_5779d967105f8481(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_12CEAD6348DF25ED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_12cead6348df25ed(regime);
                    bencher.iter(|| rust_12cead6348df25ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_12CEAD6348DF25ED.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_12cead6348df25ed(regime);
                    bencher.iter(|| reference_12cead6348df25ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_16F3C5A6F9D7B7C3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_16f3c5a6f9d7b7c3(regime);
                    bencher.iter(|| rust_16f3c5a6f9d7b7c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_16F3C5A6F9D7B7C3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_16f3c5a6f9d7b7c3(regime);
                    bencher.iter(|| reference_16f3c5a6f9d7b7c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2C8D11559A83AA61.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2c8d11559a83aa61(regime);
                    bencher.iter(|| rust_2c8d11559a83aa61(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2C8D11559A83AA61.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2c8d11559a83aa61(regime);
                    bencher.iter(|| reference_2c8d11559a83aa61(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2CAF0D559AA089FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2caf0d559aa089fb(regime);
                    bencher.iter(|| rust_2caf0d559aa089fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2CAF0D559AA089FB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2caf0d559aa089fb(regime);
                    bencher.iter(|| reference_2caf0d559aa089fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_313A809F20AB257E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_313a809f20ab257e(regime);
                    bencher.iter(|| rust_313a809f20ab257e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_313A809F20AB257E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_313a809f20ab257e(regime);
                    bencher.iter(|| reference_313a809f20ab257e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_366C97E755E68537.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_366c97e755e68537(regime);
                    bencher.iter(|| rust_366c97e755e68537(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_366C97E755E68537.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_366c97e755e68537(regime);
                    bencher.iter(|| reference_366c97e755e68537(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_36BE720454799BD0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_36be720454799bd0(regime);
                    bencher.iter(|| rust_36be720454799bd0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_36BE720454799BD0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_36be720454799bd0(regime);
                    bencher.iter(|| reference_36be720454799bd0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4228BD114B247216.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4228bd114b247216(regime);
                    bencher.iter(|| rust_4228bd114b247216(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4228BD114B247216.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4228bd114b247216(regime);
                    bencher.iter(|| reference_4228bd114b247216(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_485151033C3BB937.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_485151033c3bb937(regime);
                    bencher.iter(|| rust_485151033c3bb937(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_485151033C3BB937.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_485151033c3bb937(regime);
                    bencher.iter(|| reference_485151033c3bb937(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_59884ADC90106494.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_59884adc90106494(regime);
                    bencher.iter(|| rust_59884adc90106494(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_59884ADC90106494.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_59884adc90106494(regime);
                    bencher.iter(|| reference_59884adc90106494(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_61E503046CDED771.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_61e503046cded771(regime);
                    bencher.iter(|| rust_61e503046cded771(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_61E503046CDED771.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_61e503046cded771(regime);
                    bencher.iter(|| reference_61e503046cded771(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6895558BE4A15B09.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6895558be4a15b09(regime);
                    bencher.iter(|| rust_6895558be4a15b09(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6895558BE4A15B09.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6895558be4a15b09(regime);
                    bencher.iter(|| reference_6895558be4a15b09(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_760C2AC2CD9229F9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_760c2ac2cd9229f9(regime);
                    bencher.iter(|| rust_760c2ac2cd9229f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_760C2AC2CD9229F9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_760c2ac2cd9229f9(regime);
                    bencher.iter(|| reference_760c2ac2cd9229f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_79937DFE31BD0411.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_79937dfe31bd0411(regime);
                    bencher.iter(|| rust_79937dfe31bd0411(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_79937DFE31BD0411.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_79937dfe31bd0411(regime);
                    bencher.iter(|| reference_79937dfe31bd0411(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7DBB4A5B8960FE87.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7dbb4a5b8960fe87(regime);
                    bencher.iter(|| rust_7dbb4a5b8960fe87(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7DBB4A5B8960FE87.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7dbb4a5b8960fe87(regime);
                    bencher.iter(|| reference_7dbb4a5b8960fe87(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7F866DB2F2BD3945.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7f866db2f2bd3945(regime);
                    bencher.iter(|| rust_7f866db2f2bd3945(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7F866DB2F2BD3945.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7f866db2f2bd3945(regime);
                    bencher.iter(|| reference_7f866db2f2bd3945(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8297D503EEEEA5F3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8297d503eeeea5f3(regime);
                    bencher.iter(|| rust_8297d503eeeea5f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8297D503EEEEA5F3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8297d503eeeea5f3(regime);
                    bencher.iter(|| reference_8297d503eeeea5f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_98AC5E14B060EE5B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_98ac5e14b060ee5b(regime);
                    bencher.iter(|| rust_98ac5e14b060ee5b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_98AC5E14B060EE5B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_98ac5e14b060ee5b(regime);
                    bencher.iter(|| reference_98ac5e14b060ee5b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_99191E14B0BD537B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_99191e14b0bd537b(regime);
                    bencher.iter(|| rust_99191e14b0bd537b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_99191E14B0BD537B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_99191e14b0bd537b(regime);
                    bencher.iter(|| reference_99191e14b0bd537b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A02D2BCECEA5CBF9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a02d2bcecea5cbf9(regime);
                    bencher.iter(|| rust_a02d2bcecea5cbf9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A02D2BCECEA5CBF9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a02d2bcecea5cbf9(regime);
                    bencher.iter(|| reference_a02d2bcecea5cbf9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AEA910E5A807019F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aea910e5a807019f(regime);
                    bencher.iter(|| rust_aea910e5a807019f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AEA910E5A807019F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aea910e5a807019f(regime);
                    bencher.iter(|| reference_aea910e5a807019f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B8161BAF5108A743.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b8161baf5108a743(regime);
                    bencher.iter(|| rust_b8161baf5108a743(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B8161BAF5108A743.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b8161baf5108a743(regime);
                    bencher.iter(|| reference_b8161baf5108a743(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EDEA49633356FB6A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_edea49633356fb6a(regime);
                    bencher.iter(|| rust_edea49633356fb6a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EDEA49633356FB6A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_edea49633356fb6a(regime);
                    bencher.iter(|| reference_edea49633356fb6a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EEE3B7D25830CFCD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eee3b7d25830cfcd(regime);
                    bencher.iter(|| rust_eee3b7d25830cfcd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EEE3B7D25830CFCD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eee3b7d25830cfcd(regime);
                    bencher.iter(|| reference_eee3b7d25830cfcd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EF78310420132E6F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ef78310420132e6f(regime);
                    bencher.iter(|| rust_ef78310420132e6f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EF78310420132E6F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ef78310420132e6f(regime);
                    bencher.iter(|| reference_ef78310420132e6f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EF9D9BF980A6B125.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ef9d9bf980a6b125(regime);
                    bencher.iter(|| rust_ef9d9bf980a6b125(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EF9D9BF980A6B125.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ef9d9bf980a6b125(regime);
                    bencher.iter(|| reference_ef9d9bf980a6b125(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FC6420656B30B4AA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fc6420656b30b4aa(regime);
                    bencher.iter(|| rust_fc6420656b30b4aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FC6420656B30B4AA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fc6420656b30b4aa(regime);
                    bencher.iter(|| reference_fc6420656b30b4aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1024E0489208C5BB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1024e0489208c5bb(regime);
                    bencher.iter(|| rust_1024e0489208c5bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1024E0489208C5BB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1024e0489208c5bb(regime);
                    bencher.iter(|| reference_1024e0489208c5bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_32D4DB33EE6C2A2D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_32d4db33ee6c2a2d(regime);
                    bencher.iter(|| rust_32d4db33ee6c2a2d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_32D4DB33EE6C2A2D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_32d4db33ee6c2a2d(regime);
                    bencher.iter(|| reference_32d4db33ee6c2a2d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5007B0F4E1A75806.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5007b0f4e1a75806(regime);
                    bencher.iter(|| rust_5007b0f4e1a75806(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5007B0F4E1A75806.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5007b0f4e1a75806(regime);
                    bencher.iter(|| reference_5007b0f4e1a75806(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_B107C36B966790BA , REFERENCE_B107C36B966790BA , RUST_5779D967105F8481 , REFERENCE_5779D967105F8481 , RUST_12CEAD6348DF25ED , REFERENCE_12CEAD6348DF25ED , RUST_16F3C5A6F9D7B7C3 , REFERENCE_16F3C5A6F9D7B7C3 , RUST_2C8D11559A83AA61 , REFERENCE_2C8D11559A83AA61 , RUST_2CAF0D559AA089FB , REFERENCE_2CAF0D559AA089FB , RUST_313A809F20AB257E , REFERENCE_313A809F20AB257E , RUST_366C97E755E68537 , REFERENCE_366C97E755E68537 , RUST_36BE720454799BD0 , REFERENCE_36BE720454799BD0 , RUST_4228BD114B247216 , REFERENCE_4228BD114B247216 , RUST_485151033C3BB937 , REFERENCE_485151033C3BB937 , RUST_59884ADC90106494 , REFERENCE_59884ADC90106494 , RUST_61E503046CDED771 , REFERENCE_61E503046CDED771 , RUST_6895558BE4A15B09 , REFERENCE_6895558BE4A15B09 , RUST_760C2AC2CD9229F9 , REFERENCE_760C2AC2CD9229F9 , RUST_79937DFE31BD0411 , REFERENCE_79937DFE31BD0411 , RUST_7DBB4A5B8960FE87 , REFERENCE_7DBB4A5B8960FE87 , RUST_7F866DB2F2BD3945 , REFERENCE_7F866DB2F2BD3945 , RUST_8297D503EEEEA5F3 , REFERENCE_8297D503EEEEA5F3 , RUST_98AC5E14B060EE5B , REFERENCE_98AC5E14B060EE5B , RUST_99191E14B0BD537B , REFERENCE_99191E14B0BD537B , RUST_A02D2BCECEA5CBF9 , REFERENCE_A02D2BCECEA5CBF9 , RUST_AEA910E5A807019F , REFERENCE_AEA910E5A807019F , RUST_B8161BAF5108A743 , REFERENCE_B8161BAF5108A743 , RUST_EDEA49633356FB6A , REFERENCE_EDEA49633356FB6A , RUST_EEE3B7D25830CFCD , REFERENCE_EEE3B7D25830CFCD , RUST_EF78310420132E6F , REFERENCE_EF78310420132E6F , RUST_EF9D9BF980A6B125 , REFERENCE_EF9D9BF980A6B125 , RUST_FC6420656B30B4AA , REFERENCE_FC6420656B30B4AA , RUST_1024E0489208C5BB , REFERENCE_1024E0489208C5BB , RUST_32D4DB33EE6C2A2D , REFERENCE_32D4DB33EE6C2A2D , RUST_5007B0F4E1A75806 , REFERENCE_5007B0F4E1A75806] , } , } ,);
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
