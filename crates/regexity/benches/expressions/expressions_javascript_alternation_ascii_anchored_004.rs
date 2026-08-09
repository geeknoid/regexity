//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_alternation_ascii_anchored_004";
regexity::regex!(Native0, "^(?:data|aria)-", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^(?:data|aria)-", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^(?:url|src)\\(", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^(?:url|src)\\(", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^(?:i|lastI)ndexOf$", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^(?:i|lastI)ndexOf$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "^(?:text|application)\\/(?:x-)?(?:ecma|java)script$",
    dialect = JavaScript
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "^(?:text|application)\\/(?:x-)?(?:ecma|java)script$",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "^(?:Ui|I)nt(?:8|16|32)(?:Clamped)?Array$",
    dialect = JavaScript
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "^(?:Ui|I)nt(?:8|16|32)(?:Clamped)?Array$",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^(?:npm|jsr|https?):", dialect = JavaScript);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^(?:npm|jsr|https?):", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "^(?:every|filter|find(?:Last)?(?:Index)?|flatMap|forEach|map|reduce(?:Right)?|some|sort|toSorted)$",
    dialect = JavaScript
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "^(?:every|filter|find(?:Last)?(?:Index)?|flatMap|forEach|map|reduce(?:Right)?|some|sort|toSorted)$",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "^(?:every|filter|find(?:Last)?(?:Index)?|flatMap|forEach|map|some)$",
    dialect = JavaScript
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "^(?:every|filter|find(?:Last)?(?:Index)?|flatMap|forEach|map|some)$",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^(?:v-|:|@)", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^(?:v-|:|@)", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^(?:toggle|show|hide)$", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^(?:toggle|show|hide)$", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "^(?:script|module|commonjs)$",
    dialect = JavaScript
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^(?:script|module|commonjs)$", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^(?:pre|code|xmp)$", dialect = JavaScript);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^(?:pre|code|xmp)$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^(?:push|sort|unshift)$", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^(?:push|sort|unshift)$", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^(?:bind|call|apply)$", dialect = JavaScript);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^(?:bind|call|apply)$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^(?:gz|br|map)$", dialect = JavaScript);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^(?:gz|br|map)$", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^(?:if|else|else-if)$", dialect = JavaScript);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^(?:if|else|else-if)$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^(?:alert|confirm|prompt)$", dialect = JavaScript);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^(?:alert|confirm|prompt)$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "^(?:cubic-bezier|steps|linear)\\(",
    dialect = JavaScript
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^(?:cubic-bezier|steps|linear)\\(", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "^(?:node|bun|deno)@runtime:",
    dialect = JavaScript
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^(?:node|bun|deno)@runtime:", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "^(?:Disallow|Enforce|Require) ",
    dialect = JavaScript
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^(?:Disallow|Enforce|Require) ", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "^(?:DoWhile|For|While)Statement$",
    dialect = JavaScript
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^(?:DoWhile|For|While)Statement$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "^(?:Binary|Logical|Conditional)Expression$",
    dialect = JavaScript
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "^(?:Binary|Logical|Conditional)Expression$",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "^(?:ArrowFunction|Class|Function)Expression$",
    dialect = JavaScript
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "^(?:ArrowFunction|Class|Function)Expression$",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "^(?:file|link|workspace):\\/*([A-Z]:)",
    dialect = JavaScript
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "^(?:file|link|workspace):\\/*([A-Z]:)",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "^(?:input|select|textarea|keygen)",
    dialect = JavaScript
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^(?:input|select|textarea|keygen)", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "^(?:boolean|number|string|undefined)$",
    dialect = JavaScript
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "^(?:boolean|number|string|undefined)$",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "^(?:input|select|textarea|button)$",
    dialect = JavaScript
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^(?:input|select|textarea|button)$", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "^(?:Program|BlockStatement|StaticBlock|SwitchCase)$",
    dialect = JavaScript
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "^(?:Program|BlockStatement|StaticBlock|SwitchCase)$",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "^(?:element|image|cross-fade|image-set)\\(",
    dialect = JavaScript
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "^(?:element|image|cross-fade|image-set)\\(",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "^Vector|^Matrix|^Quaternion|^Euler|^Color$|^Box|^Sphere|^Ray|^Plane|^Frustum|^Triangle",
    dialect = JavaScript
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "^Vector|^Matrix|^Quaternion|^Euler|^Color$|^Box|^Sphere|^Ray|^Plane|^Frustum|^Triangle",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "^(?:submit|button|image|reset|file)$",
    dialect = JavaScript
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "^(?:submit|button|image|reset|file)$",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "^(?:JSXElement|RegularExpression|String|Template|PrivateIdentifier)$",
    dialect = JavaScript
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "^(?:JSXElement|RegularExpression|String|Template|PrivateIdentifier)$",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 9254usize,
        id: "3c71792e52bec8d9",
        pattern: "^(?:data|aria)-",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/packages/compiler-dom/src/transforms/stringifyStatic.ts",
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
        index: 9319usize,
        id: "fedd526c47e72134",
        pattern: "^(?:url|src)\\(",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/syntax.js",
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
        index: 9292usize,
        id: "a57316be31ec2bf1",
        pattern: "^(?:i|lastI)ndexOf$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/no-implicit-coercion.js",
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
        index: 9314usize,
        id: "cb3e1124da0a5e32",
        pattern: "^(?:text|application)\\/(?:x-)?(?:ecma|java)script$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/util/dataURL.js",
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
        index: 9127usize,
        id: "fe199675cf17894c",
        pattern: "^(?:Ui|I)nt(?:8|16|32)(?:Clamped)?Array$",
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
        index: 9298usize,
        id: "c041e6f10706919d",
        pattern: "^(?:npm|jsr|https?):",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/deno/DenoTargetPlugin.js",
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
        index: 9261usize,
        id: "96c0c735c290f77d",
        pattern: "^(?:every|filter|find(?:Last)?(?:Index)?|flatMap|forEach|map|reduce(?:Right)?|some|sort|toSorted)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/array-callback-return.js",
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
        index: 9262usize,
        id: "48fbe9e9e5b06a76",
        pattern: "^(?:every|filter|find(?:Last)?(?:Index)?|flatMap|forEach|map|some)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/utils/ast-utils.js",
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
        index: 9321usize,
        id: "ece3438d5881ee98",
        pattern: "^(?:v-|:|@)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/packages/runtime-core/src/compat/global.ts",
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
        index: 9315usize,
        id: "2054fe1d11947c2c",
        pattern: "^(?:toggle|show|hide)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jquery/jquery/blob/71c0dd14927c41d1aab5ce5ef2687d7808a4186b/src/effects.js",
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
        index: 9309usize,
        id: "3c67db589f452076",
        pattern: "^(?:script|module|commonjs)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/languages/js/validate-language-options.js",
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
        index: 9304usize,
        id: "461431fa14584940",
        pattern: "^(?:pre|code|xmp)$",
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
        index: 9305usize,
        id: "4b996b8b64dade16",
        pattern: "^(?:push|sort|unshift)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/lodash/lodash/blob/a666ba591064c8011988275790ad7d625279f09c/lodash.js",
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
        index: 9246usize,
        id: "4e148a33f7a27aea",
        pattern: "^(?:bind|call|apply)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/utils/ast-utils.js",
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
        index: 9272usize,
        id: "cc78bc41770f3732",
        pattern: "^(?:gz|br|map)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/ManifestPlugin.js",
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
        index: 9285usize,
        id: "d31287b1380aa494",
        pattern: "^(?:if|else|else-if)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/packages/compiler-core/src/transforms/vIf.ts",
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
        index: 9236usize,
        id: "e029878c2358b51b",
        pattern: "^(?:alert|confirm|prompt)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/no-alert.js",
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
        index: 9253usize,
        id: "21f3ef79c392256f",
        pattern: "^(?:cubic-bezier|steps|linear)\\(",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/syntax.js",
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
        index: 9296usize,
        id: "5b7a6d01077e045e",
        pattern: "^(?:node|bun|deno)@runtime:",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/deps/path/src/index.ts",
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
        index: 9099usize,
        id: "cfd78b0203c9eab3",
        pattern: "^(?:Disallow|Enforce|Require) ",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/tools/update-rule-type-headers.js",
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
        index: 9101usize,
        id: "3e593a056fd6e4ae",
        pattern: "^(?:DoWhile|For|While)Statement$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/no-unmodified-loop-condition.js",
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
        index: 9091usize,
        id: "80a55c32d1a00cdb",
        pattern: "^(?:Binary|Logical|Conditional)Expression$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/no-mixed-operators.js",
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
        index: 9090usize,
        id: "cac582f9a55511ca",
        pattern: "^(?:ArrowFunction|Class|Function)Expression$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/no-unmodified-loop-condition.js",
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
        index: 9264usize,
        id: "b0975f9bae6a6910",
        pattern: "^(?:file|link|workspace):\\/*([A-Z]:)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/resolving/local-resolver/src/parseBareSpecifier.ts",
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
        index: 9289usize,
        id: "15a9516fd274bac6",
        pattern: "^(?:input|select|textarea|keygen)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jquery/jquery/blob/71c0dd14927c41d1aab5ce5ef2687d7808a4186b/src/serialize.js",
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
        index: 9247usize,
        id: "3297364f587864b1",
        pattern: "^(?:boolean|number|string|undefined)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/lodash/lodash/blob/a666ba591064c8011988275790ad7d625279f09c/perf/perf.js",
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
        index: 9288usize,
        id: "6141a14a7a496089",
        pattern: "^(?:input|select|textarea|button)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jquery/jquery/blob/71c0dd14927c41d1aab5ce5ef2687d7808a4186b/src/attributes/prop.js",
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
        index: 9112usize,
        id: "a74877aa572aa780",
        pattern: "^(?:Program|BlockStatement|StaticBlock|SwitchCase)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/prefer-const.js",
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
        index: 9258usize,
        id: "6123bfdeb123c94b",
        pattern: "^(?:element|image|cross-fade|image-set)\\(",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/tailwindcss/src/utils/infer-data-type.ts",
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
        index: 10895usize,
        id: "ec06ca08de71bcb5",
        pattern: "^Vector|^Matrix|^Quaternion|^Euler|^Color$|^Box|^Sphere|^Ray|^Plane|^Frustum|^Triangle",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/utils/llms/build.js",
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
        index: 9312usize,
        id: "8045164dcd60e68b",
        pattern: "^(?:submit|button|image|reset|file)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jquery/jquery/blob/71c0dd14927c41d1aab5ce5ef2687d7808a4186b/src/serialize.js",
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
        index: 9108usize,
        id: "bd28d8ab7bb406eb",
        pattern: "^(?:JSXElement|RegularExpression|String|Template|PrivateIdentifier)$",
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
    fn setup_rust_3c71792e52bec8d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3C71792E52BEC8D9,
        GROUP_NAME,
        "count_rust_data_aria_3c71792e52bec8d9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3c71792e52bec8d9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3c71792e52bec8d9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3c71792e52bec8d9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3c71792e52bec8d9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3c71792e52bec8d9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3c71792e52bec8d9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3c71792e52bec8d9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3c71792e52bec8d9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3c71792e52bec8d9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3c71792e52bec8d9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3c71792e52bec8d9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3c71792e52bec8d9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3c71792e52bec8d9)]
    fn rust_3c71792e52bec8d9(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3c71792e52bec8d9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3c71792e52bec8d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3C71792E52BEC8D9,
        GROUP_NAME,
        "count_rust_data_aria_3c71792e52bec8d9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3c71792e52bec8d9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3c71792e52bec8d9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3c71792e52bec8d9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3c71792e52bec8d9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3c71792e52bec8d9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3c71792e52bec8d9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3c71792e52bec8d9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3c71792e52bec8d9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3c71792e52bec8d9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3c71792e52bec8d9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3c71792e52bec8d9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3c71792e52bec8d9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3c71792e52bec8d9)]
    fn reference_3c71792e52bec8d9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3c71792e52bec8d9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fedd526c47e72134(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FEDD526C47E72134,
        GROUP_NAME,
        "count_rust_url_src_fedd526c47e72134"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fedd526c47e72134)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fedd526c47e72134)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fedd526c47e72134)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fedd526c47e72134)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fedd526c47e72134)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fedd526c47e72134)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fedd526c47e72134)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fedd526c47e72134)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fedd526c47e72134)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fedd526c47e72134)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fedd526c47e72134)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fedd526c47e72134)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fedd526c47e72134)]
    fn rust_fedd526c47e72134(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fedd526c47e72134"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fedd526c47e72134(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FEDD526C47E72134,
        GROUP_NAME,
        "count_rust_url_src_fedd526c47e72134"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fedd526c47e72134)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fedd526c47e72134)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fedd526c47e72134)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fedd526c47e72134)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fedd526c47e72134)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fedd526c47e72134)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fedd526c47e72134)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fedd526c47e72134)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fedd526c47e72134)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fedd526c47e72134)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fedd526c47e72134)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fedd526c47e72134)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fedd526c47e72134)]
    fn reference_fedd526c47e72134(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fedd526c47e72134"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a57316be31ec2bf1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A57316BE31EC2BF1,
        GROUP_NAME,
        "count_rust_i_lasti_ndexof_a57316be31ec2bf1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a57316be31ec2bf1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a57316be31ec2bf1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a57316be31ec2bf1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a57316be31ec2bf1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a57316be31ec2bf1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a57316be31ec2bf1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a57316be31ec2bf1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a57316be31ec2bf1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a57316be31ec2bf1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a57316be31ec2bf1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a57316be31ec2bf1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a57316be31ec2bf1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a57316be31ec2bf1)]
    fn rust_a57316be31ec2bf1(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a57316be31ec2bf1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a57316be31ec2bf1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A57316BE31EC2BF1,
        GROUP_NAME,
        "count_rust_i_lasti_ndexof_a57316be31ec2bf1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a57316be31ec2bf1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a57316be31ec2bf1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a57316be31ec2bf1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a57316be31ec2bf1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a57316be31ec2bf1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a57316be31ec2bf1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a57316be31ec2bf1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a57316be31ec2bf1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a57316be31ec2bf1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a57316be31ec2bf1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a57316be31ec2bf1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a57316be31ec2bf1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a57316be31ec2bf1)]
    fn reference_a57316be31ec2bf1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a57316be31ec2bf1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cb3e1124da0a5e32(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CB3E1124DA0A5E32,
        GROUP_NAME,
        "count_rust_text_application_x_ecma_cb3e1124da0a5e32"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cb3e1124da0a5e32)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cb3e1124da0a5e32)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cb3e1124da0a5e32)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cb3e1124da0a5e32)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cb3e1124da0a5e32)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cb3e1124da0a5e32)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cb3e1124da0a5e32)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cb3e1124da0a5e32)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cb3e1124da0a5e32)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cb3e1124da0a5e32)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cb3e1124da0a5e32)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cb3e1124da0a5e32)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cb3e1124da0a5e32)]
    fn rust_cb3e1124da0a5e32(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cb3e1124da0a5e32"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cb3e1124da0a5e32(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CB3E1124DA0A5E32,
        GROUP_NAME,
        "count_rust_text_application_x_ecma_cb3e1124da0a5e32"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cb3e1124da0a5e32)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cb3e1124da0a5e32)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cb3e1124da0a5e32)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cb3e1124da0a5e32)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cb3e1124da0a5e32)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cb3e1124da0a5e32)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cb3e1124da0a5e32)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cb3e1124da0a5e32)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cb3e1124da0a5e32)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cb3e1124da0a5e32)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cb3e1124da0a5e32)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cb3e1124da0a5e32)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cb3e1124da0a5e32)]
    fn reference_cb3e1124da0a5e32(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cb3e1124da0a5e32"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fe199675cf17894c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FE199675CF17894C,
        GROUP_NAME,
        "count_rust_ui_i_nt_8_fe199675cf17894c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fe199675cf17894c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fe199675cf17894c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fe199675cf17894c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fe199675cf17894c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fe199675cf17894c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fe199675cf17894c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fe199675cf17894c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fe199675cf17894c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fe199675cf17894c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fe199675cf17894c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fe199675cf17894c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fe199675cf17894c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fe199675cf17894c)]
    fn rust_fe199675cf17894c(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fe199675cf17894c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fe199675cf17894c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FE199675CF17894C,
        GROUP_NAME,
        "count_rust_ui_i_nt_8_fe199675cf17894c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fe199675cf17894c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fe199675cf17894c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fe199675cf17894c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fe199675cf17894c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fe199675cf17894c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fe199675cf17894c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fe199675cf17894c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fe199675cf17894c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fe199675cf17894c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fe199675cf17894c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fe199675cf17894c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fe199675cf17894c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fe199675cf17894c)]
    fn reference_fe199675cf17894c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fe199675cf17894c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c041e6f10706919d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C041E6F10706919D,
        GROUP_NAME,
        "count_rust_npm_jsr_https_c041e6f10706919d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c041e6f10706919d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c041e6f10706919d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c041e6f10706919d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c041e6f10706919d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c041e6f10706919d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c041e6f10706919d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c041e6f10706919d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c041e6f10706919d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c041e6f10706919d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c041e6f10706919d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c041e6f10706919d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c041e6f10706919d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c041e6f10706919d)]
    fn rust_c041e6f10706919d(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c041e6f10706919d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c041e6f10706919d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C041E6F10706919D,
        GROUP_NAME,
        "count_rust_npm_jsr_https_c041e6f10706919d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c041e6f10706919d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c041e6f10706919d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c041e6f10706919d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c041e6f10706919d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c041e6f10706919d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c041e6f10706919d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c041e6f10706919d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c041e6f10706919d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c041e6f10706919d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c041e6f10706919d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c041e6f10706919d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c041e6f10706919d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c041e6f10706919d)]
    fn reference_c041e6f10706919d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c041e6f10706919d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_96c0c735c290f77d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_96C0C735C290F77D,
        GROUP_NAME,
        "count_rust_every_filter_find_last_96c0c735c290f77d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_96c0c735c290f77d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_96c0c735c290f77d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_96c0c735c290f77d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_96c0c735c290f77d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_96c0c735c290f77d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_96c0c735c290f77d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_96c0c735c290f77d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_96c0c735c290f77d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_96c0c735c290f77d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_96c0c735c290f77d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_96c0c735c290f77d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_96c0c735c290f77d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_96c0c735c290f77d)]
    fn rust_96c0c735c290f77d(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_96c0c735c290f77d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_96c0c735c290f77d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_96C0C735C290F77D,
        GROUP_NAME,
        "count_rust_every_filter_find_last_96c0c735c290f77d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_96c0c735c290f77d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_96c0c735c290f77d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_96c0c735c290f77d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_96c0c735c290f77d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_96c0c735c290f77d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_96c0c735c290f77d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_96c0c735c290f77d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_96c0c735c290f77d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_96c0c735c290f77d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_96c0c735c290f77d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_96c0c735c290f77d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_96c0c735c290f77d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_96c0c735c290f77d)]
    fn reference_96c0c735c290f77d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_96c0c735c290f77d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_48fbe9e9e5b06a76(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_48FBE9E9E5B06A76,
        GROUP_NAME,
        "count_rust_every_filter_find_last_48fbe9e9e5b06a76"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_48fbe9e9e5b06a76)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_48fbe9e9e5b06a76)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_48fbe9e9e5b06a76)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_48fbe9e9e5b06a76)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_48fbe9e9e5b06a76)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_48fbe9e9e5b06a76)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_48fbe9e9e5b06a76)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_48fbe9e9e5b06a76)]
    #[bench::space_run(args = (8usize), setup = setup_rust_48fbe9e9e5b06a76)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_48fbe9e9e5b06a76)]
    #[bench::alternating(args = (10usize), setup = setup_rust_48fbe9e9e5b06a76)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_48fbe9e9e5b06a76)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_48fbe9e9e5b06a76)]
    fn rust_48fbe9e9e5b06a76(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_48fbe9e9e5b06a76"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_48fbe9e9e5b06a76(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_48FBE9E9E5B06A76,
        GROUP_NAME,
        "count_rust_every_filter_find_last_48fbe9e9e5b06a76"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_48fbe9e9e5b06a76)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_48fbe9e9e5b06a76)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_48fbe9e9e5b06a76)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_48fbe9e9e5b06a76)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_48fbe9e9e5b06a76)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_48fbe9e9e5b06a76)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_48fbe9e9e5b06a76)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_48fbe9e9e5b06a76)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_48fbe9e9e5b06a76)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_48fbe9e9e5b06a76)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_48fbe9e9e5b06a76)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_48fbe9e9e5b06a76)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_48fbe9e9e5b06a76)]
    fn reference_48fbe9e9e5b06a76(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_48fbe9e9e5b06a76"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ece3438d5881ee98(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_ECE3438D5881EE98, GROUP_NAME, "count_rust_v_ece3438d5881ee98")]
    #[bench::empty(args = (0usize), setup = setup_rust_ece3438d5881ee98)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ece3438d5881ee98)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ece3438d5881ee98)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ece3438d5881ee98)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ece3438d5881ee98)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ece3438d5881ee98)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ece3438d5881ee98)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ece3438d5881ee98)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ece3438d5881ee98)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ece3438d5881ee98)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ece3438d5881ee98)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ece3438d5881ee98)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ece3438d5881ee98)]
    fn rust_ece3438d5881ee98(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ece3438d5881ee98"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ece3438d5881ee98(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ECE3438D5881EE98,
        GROUP_NAME,
        "count_rust_v_ece3438d5881ee98"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ece3438d5881ee98)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ece3438d5881ee98)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ece3438d5881ee98)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ece3438d5881ee98)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ece3438d5881ee98)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ece3438d5881ee98)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ece3438d5881ee98)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ece3438d5881ee98)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ece3438d5881ee98)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ece3438d5881ee98)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ece3438d5881ee98)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ece3438d5881ee98)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ece3438d5881ee98)]
    fn reference_ece3438d5881ee98(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ece3438d5881ee98"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2054fe1d11947c2c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2054FE1D11947C2C,
        GROUP_NAME,
        "count_rust_toggle_show_hide_2054fe1d11947c2c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2054fe1d11947c2c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2054fe1d11947c2c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2054fe1d11947c2c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2054fe1d11947c2c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2054fe1d11947c2c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2054fe1d11947c2c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2054fe1d11947c2c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2054fe1d11947c2c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2054fe1d11947c2c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2054fe1d11947c2c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2054fe1d11947c2c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2054fe1d11947c2c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2054fe1d11947c2c)]
    fn rust_2054fe1d11947c2c(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2054fe1d11947c2c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2054fe1d11947c2c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2054FE1D11947C2C,
        GROUP_NAME,
        "count_rust_toggle_show_hide_2054fe1d11947c2c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2054fe1d11947c2c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2054fe1d11947c2c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2054fe1d11947c2c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2054fe1d11947c2c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2054fe1d11947c2c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2054fe1d11947c2c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2054fe1d11947c2c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2054fe1d11947c2c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2054fe1d11947c2c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2054fe1d11947c2c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2054fe1d11947c2c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2054fe1d11947c2c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2054fe1d11947c2c)]
    fn reference_2054fe1d11947c2c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2054fe1d11947c2c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3c67db589f452076(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3C67DB589F452076,
        GROUP_NAME,
        "count_rust_script_module_commonjs_3c67db589f452076"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3c67db589f452076)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3c67db589f452076)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3c67db589f452076)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3c67db589f452076)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3c67db589f452076)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3c67db589f452076)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3c67db589f452076)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3c67db589f452076)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3c67db589f452076)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3c67db589f452076)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3c67db589f452076)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3c67db589f452076)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3c67db589f452076)]
    fn rust_3c67db589f452076(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3c67db589f452076"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3c67db589f452076(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3C67DB589F452076,
        GROUP_NAME,
        "count_rust_script_module_commonjs_3c67db589f452076"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3c67db589f452076)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3c67db589f452076)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3c67db589f452076)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3c67db589f452076)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3c67db589f452076)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3c67db589f452076)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3c67db589f452076)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3c67db589f452076)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3c67db589f452076)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3c67db589f452076)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3c67db589f452076)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3c67db589f452076)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3c67db589f452076)]
    fn reference_3c67db589f452076(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3c67db589f452076"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_461431fa14584940(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_461431FA14584940,
        GROUP_NAME,
        "count_rust_pre_code_xmp_461431fa14584940"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_461431fa14584940)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_461431fa14584940)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_461431fa14584940)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_461431fa14584940)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_461431fa14584940)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_461431fa14584940)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_461431fa14584940)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_461431fa14584940)]
    #[bench::space_run(args = (8usize), setup = setup_rust_461431fa14584940)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_461431fa14584940)]
    #[bench::alternating(args = (10usize), setup = setup_rust_461431fa14584940)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_461431fa14584940)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_461431fa14584940)]
    fn rust_461431fa14584940(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_461431fa14584940"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_461431fa14584940(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_461431FA14584940,
        GROUP_NAME,
        "count_rust_pre_code_xmp_461431fa14584940"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_461431fa14584940)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_461431fa14584940)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_461431fa14584940)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_461431fa14584940)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_461431fa14584940)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_461431fa14584940)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_461431fa14584940)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_461431fa14584940)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_461431fa14584940)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_461431fa14584940)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_461431fa14584940)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_461431fa14584940)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_461431fa14584940)]
    fn reference_461431fa14584940(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_461431fa14584940"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4b996b8b64dade16(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4B996B8B64DADE16,
        GROUP_NAME,
        "count_rust_push_sort_unshift_4b996b8b64dade16"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4b996b8b64dade16)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4b996b8b64dade16)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4b996b8b64dade16)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4b996b8b64dade16)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4b996b8b64dade16)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4b996b8b64dade16)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4b996b8b64dade16)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4b996b8b64dade16)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4b996b8b64dade16)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4b996b8b64dade16)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4b996b8b64dade16)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4b996b8b64dade16)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4b996b8b64dade16)]
    fn rust_4b996b8b64dade16(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4b996b8b64dade16"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4b996b8b64dade16(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4B996B8B64DADE16,
        GROUP_NAME,
        "count_rust_push_sort_unshift_4b996b8b64dade16"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4b996b8b64dade16)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4b996b8b64dade16)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4b996b8b64dade16)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4b996b8b64dade16)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4b996b8b64dade16)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4b996b8b64dade16)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4b996b8b64dade16)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4b996b8b64dade16)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4b996b8b64dade16)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4b996b8b64dade16)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4b996b8b64dade16)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4b996b8b64dade16)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4b996b8b64dade16)]
    fn reference_4b996b8b64dade16(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4b996b8b64dade16"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4e148a33f7a27aea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4E148A33F7A27AEA,
        GROUP_NAME,
        "count_rust_bind_call_apply_4e148a33f7a27aea"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4e148a33f7a27aea)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4e148a33f7a27aea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4e148a33f7a27aea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4e148a33f7a27aea)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4e148a33f7a27aea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4e148a33f7a27aea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4e148a33f7a27aea)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4e148a33f7a27aea)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4e148a33f7a27aea)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4e148a33f7a27aea)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4e148a33f7a27aea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4e148a33f7a27aea)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4e148a33f7a27aea)]
    fn rust_4e148a33f7a27aea(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4e148a33f7a27aea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4e148a33f7a27aea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4E148A33F7A27AEA,
        GROUP_NAME,
        "count_rust_bind_call_apply_4e148a33f7a27aea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4e148a33f7a27aea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4e148a33f7a27aea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4e148a33f7a27aea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4e148a33f7a27aea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4e148a33f7a27aea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4e148a33f7a27aea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4e148a33f7a27aea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4e148a33f7a27aea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4e148a33f7a27aea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4e148a33f7a27aea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4e148a33f7a27aea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4e148a33f7a27aea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4e148a33f7a27aea)]
    fn reference_4e148a33f7a27aea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4e148a33f7a27aea"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cc78bc41770f3732(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CC78BC41770F3732,
        GROUP_NAME,
        "count_rust_gz_br_map_cc78bc41770f3732"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cc78bc41770f3732)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cc78bc41770f3732)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cc78bc41770f3732)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cc78bc41770f3732)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cc78bc41770f3732)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cc78bc41770f3732)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cc78bc41770f3732)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cc78bc41770f3732)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cc78bc41770f3732)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cc78bc41770f3732)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cc78bc41770f3732)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cc78bc41770f3732)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cc78bc41770f3732)]
    fn rust_cc78bc41770f3732(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cc78bc41770f3732"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cc78bc41770f3732(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CC78BC41770F3732,
        GROUP_NAME,
        "count_rust_gz_br_map_cc78bc41770f3732"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cc78bc41770f3732)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cc78bc41770f3732)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cc78bc41770f3732)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cc78bc41770f3732)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cc78bc41770f3732)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cc78bc41770f3732)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cc78bc41770f3732)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cc78bc41770f3732)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cc78bc41770f3732)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cc78bc41770f3732)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cc78bc41770f3732)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cc78bc41770f3732)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cc78bc41770f3732)]
    fn reference_cc78bc41770f3732(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cc78bc41770f3732"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d31287b1380aa494(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D31287B1380AA494,
        GROUP_NAME,
        "count_rust_if_else_else_if_d31287b1380aa494"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d31287b1380aa494)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d31287b1380aa494)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d31287b1380aa494)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d31287b1380aa494)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d31287b1380aa494)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d31287b1380aa494)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d31287b1380aa494)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d31287b1380aa494)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d31287b1380aa494)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d31287b1380aa494)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d31287b1380aa494)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d31287b1380aa494)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d31287b1380aa494)]
    fn rust_d31287b1380aa494(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d31287b1380aa494"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d31287b1380aa494(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D31287B1380AA494,
        GROUP_NAME,
        "count_rust_if_else_else_if_d31287b1380aa494"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d31287b1380aa494)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d31287b1380aa494)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d31287b1380aa494)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d31287b1380aa494)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d31287b1380aa494)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d31287b1380aa494)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d31287b1380aa494)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d31287b1380aa494)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d31287b1380aa494)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d31287b1380aa494)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d31287b1380aa494)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d31287b1380aa494)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d31287b1380aa494)]
    fn reference_d31287b1380aa494(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d31287b1380aa494"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e029878c2358b51b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E029878C2358B51B,
        GROUP_NAME,
        "count_rust_alert_confirm_prompt_e029878c2358b51b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e029878c2358b51b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e029878c2358b51b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e029878c2358b51b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e029878c2358b51b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e029878c2358b51b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e029878c2358b51b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e029878c2358b51b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e029878c2358b51b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e029878c2358b51b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e029878c2358b51b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e029878c2358b51b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e029878c2358b51b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e029878c2358b51b)]
    fn rust_e029878c2358b51b(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e029878c2358b51b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e029878c2358b51b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E029878C2358B51B,
        GROUP_NAME,
        "count_rust_alert_confirm_prompt_e029878c2358b51b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e029878c2358b51b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e029878c2358b51b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e029878c2358b51b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e029878c2358b51b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e029878c2358b51b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e029878c2358b51b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e029878c2358b51b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e029878c2358b51b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e029878c2358b51b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e029878c2358b51b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e029878c2358b51b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e029878c2358b51b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e029878c2358b51b)]
    fn reference_e029878c2358b51b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e029878c2358b51b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_21f3ef79c392256f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_21F3EF79C392256F,
        GROUP_NAME,
        "count_rust_cubic_bezier_steps_linear_21f3ef79c392256f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_21f3ef79c392256f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_21f3ef79c392256f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_21f3ef79c392256f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_21f3ef79c392256f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_21f3ef79c392256f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_21f3ef79c392256f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_21f3ef79c392256f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_21f3ef79c392256f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_21f3ef79c392256f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_21f3ef79c392256f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_21f3ef79c392256f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_21f3ef79c392256f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_21f3ef79c392256f)]
    fn rust_21f3ef79c392256f(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_21f3ef79c392256f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_21f3ef79c392256f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_21F3EF79C392256F,
        GROUP_NAME,
        "count_rust_cubic_bezier_steps_linear_21f3ef79c392256f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_21f3ef79c392256f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_21f3ef79c392256f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_21f3ef79c392256f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_21f3ef79c392256f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_21f3ef79c392256f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_21f3ef79c392256f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_21f3ef79c392256f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_21f3ef79c392256f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_21f3ef79c392256f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_21f3ef79c392256f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_21f3ef79c392256f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_21f3ef79c392256f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_21f3ef79c392256f)]
    fn reference_21f3ef79c392256f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_21f3ef79c392256f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5b7a6d01077e045e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5B7A6D01077E045E,
        GROUP_NAME,
        "count_rust_node_bun_deno_runtime_5b7a6d01077e045e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5b7a6d01077e045e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5b7a6d01077e045e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5b7a6d01077e045e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5b7a6d01077e045e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5b7a6d01077e045e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5b7a6d01077e045e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5b7a6d01077e045e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5b7a6d01077e045e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5b7a6d01077e045e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5b7a6d01077e045e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5b7a6d01077e045e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5b7a6d01077e045e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5b7a6d01077e045e)]
    fn rust_5b7a6d01077e045e(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5b7a6d01077e045e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5b7a6d01077e045e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5B7A6D01077E045E,
        GROUP_NAME,
        "count_rust_node_bun_deno_runtime_5b7a6d01077e045e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5b7a6d01077e045e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5b7a6d01077e045e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5b7a6d01077e045e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5b7a6d01077e045e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5b7a6d01077e045e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5b7a6d01077e045e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5b7a6d01077e045e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5b7a6d01077e045e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5b7a6d01077e045e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5b7a6d01077e045e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5b7a6d01077e045e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5b7a6d01077e045e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5b7a6d01077e045e)]
    fn reference_5b7a6d01077e045e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5b7a6d01077e045e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cfd78b0203c9eab3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CFD78B0203C9EAB3,
        GROUP_NAME,
        "count_rust_disallow_enforce_require_cfd78b0203c9eab3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cfd78b0203c9eab3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cfd78b0203c9eab3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cfd78b0203c9eab3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cfd78b0203c9eab3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cfd78b0203c9eab3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cfd78b0203c9eab3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cfd78b0203c9eab3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cfd78b0203c9eab3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cfd78b0203c9eab3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cfd78b0203c9eab3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cfd78b0203c9eab3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cfd78b0203c9eab3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cfd78b0203c9eab3)]
    fn rust_cfd78b0203c9eab3(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cfd78b0203c9eab3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cfd78b0203c9eab3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CFD78B0203C9EAB3,
        GROUP_NAME,
        "count_rust_disallow_enforce_require_cfd78b0203c9eab3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cfd78b0203c9eab3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cfd78b0203c9eab3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cfd78b0203c9eab3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cfd78b0203c9eab3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cfd78b0203c9eab3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cfd78b0203c9eab3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cfd78b0203c9eab3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cfd78b0203c9eab3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cfd78b0203c9eab3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cfd78b0203c9eab3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cfd78b0203c9eab3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cfd78b0203c9eab3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cfd78b0203c9eab3)]
    fn reference_cfd78b0203c9eab3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cfd78b0203c9eab3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3e593a056fd6e4ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3E593A056FD6E4AE,
        GROUP_NAME,
        "count_rust_dowhile_for_while_statement_3e593a056fd6e4ae"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3e593a056fd6e4ae)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3e593a056fd6e4ae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3e593a056fd6e4ae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3e593a056fd6e4ae)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3e593a056fd6e4ae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3e593a056fd6e4ae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3e593a056fd6e4ae)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3e593a056fd6e4ae)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3e593a056fd6e4ae)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3e593a056fd6e4ae)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3e593a056fd6e4ae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3e593a056fd6e4ae)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3e593a056fd6e4ae)]
    fn rust_3e593a056fd6e4ae(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3e593a056fd6e4ae"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3e593a056fd6e4ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3E593A056FD6E4AE,
        GROUP_NAME,
        "count_rust_dowhile_for_while_statement_3e593a056fd6e4ae"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3e593a056fd6e4ae)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3e593a056fd6e4ae)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3e593a056fd6e4ae)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3e593a056fd6e4ae)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3e593a056fd6e4ae)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3e593a056fd6e4ae)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3e593a056fd6e4ae)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3e593a056fd6e4ae)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3e593a056fd6e4ae)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3e593a056fd6e4ae)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3e593a056fd6e4ae)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3e593a056fd6e4ae)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3e593a056fd6e4ae)]
    fn reference_3e593a056fd6e4ae(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3e593a056fd6e4ae"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_80a55c32d1a00cdb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_80A55C32D1A00CDB,
        GROUP_NAME,
        "count_rust_binary_logical_conditional_e_80a55c32d1a00cdb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_80a55c32d1a00cdb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_80a55c32d1a00cdb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_80a55c32d1a00cdb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_80a55c32d1a00cdb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_80a55c32d1a00cdb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_80a55c32d1a00cdb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_80a55c32d1a00cdb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_80a55c32d1a00cdb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_80a55c32d1a00cdb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_80a55c32d1a00cdb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_80a55c32d1a00cdb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_80a55c32d1a00cdb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_80a55c32d1a00cdb)]
    fn rust_80a55c32d1a00cdb(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_80a55c32d1a00cdb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_80a55c32d1a00cdb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_80A55C32D1A00CDB,
        GROUP_NAME,
        "count_rust_binary_logical_conditional_e_80a55c32d1a00cdb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_80a55c32d1a00cdb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_80a55c32d1a00cdb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_80a55c32d1a00cdb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_80a55c32d1a00cdb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_80a55c32d1a00cdb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_80a55c32d1a00cdb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_80a55c32d1a00cdb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_80a55c32d1a00cdb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_80a55c32d1a00cdb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_80a55c32d1a00cdb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_80a55c32d1a00cdb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_80a55c32d1a00cdb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_80a55c32d1a00cdb)]
    fn reference_80a55c32d1a00cdb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_80a55c32d1a00cdb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cac582f9a55511ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CAC582F9A55511CA,
        GROUP_NAME,
        "count_rust_arrowfunction_class_function_cac582f9a55511ca"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cac582f9a55511ca)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cac582f9a55511ca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cac582f9a55511ca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cac582f9a55511ca)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cac582f9a55511ca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cac582f9a55511ca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cac582f9a55511ca)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cac582f9a55511ca)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cac582f9a55511ca)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cac582f9a55511ca)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cac582f9a55511ca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cac582f9a55511ca)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cac582f9a55511ca)]
    fn rust_cac582f9a55511ca(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cac582f9a55511ca"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cac582f9a55511ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CAC582F9A55511CA,
        GROUP_NAME,
        "count_rust_arrowfunction_class_function_cac582f9a55511ca"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cac582f9a55511ca)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cac582f9a55511ca)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cac582f9a55511ca)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cac582f9a55511ca)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cac582f9a55511ca)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cac582f9a55511ca)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cac582f9a55511ca)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cac582f9a55511ca)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cac582f9a55511ca)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cac582f9a55511ca)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cac582f9a55511ca)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cac582f9a55511ca)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cac582f9a55511ca)]
    fn reference_cac582f9a55511ca(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cac582f9a55511ca"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b0975f9bae6a6910(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B0975F9BAE6A6910,
        GROUP_NAME,
        "count_rust_file_link_workspace_a_b0975f9bae6a6910"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b0975f9bae6a6910)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b0975f9bae6a6910)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b0975f9bae6a6910)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b0975f9bae6a6910)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b0975f9bae6a6910)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b0975f9bae6a6910)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b0975f9bae6a6910)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b0975f9bae6a6910)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b0975f9bae6a6910)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b0975f9bae6a6910)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b0975f9bae6a6910)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b0975f9bae6a6910)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b0975f9bae6a6910)]
    fn rust_b0975f9bae6a6910(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b0975f9bae6a6910"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b0975f9bae6a6910(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B0975F9BAE6A6910,
        GROUP_NAME,
        "count_rust_file_link_workspace_a_b0975f9bae6a6910"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b0975f9bae6a6910)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b0975f9bae6a6910)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b0975f9bae6a6910)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b0975f9bae6a6910)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b0975f9bae6a6910)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b0975f9bae6a6910)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b0975f9bae6a6910)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b0975f9bae6a6910)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b0975f9bae6a6910)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b0975f9bae6a6910)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b0975f9bae6a6910)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b0975f9bae6a6910)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b0975f9bae6a6910)]
    fn reference_b0975f9bae6a6910(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b0975f9bae6a6910"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_15a9516fd274bac6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_15A9516FD274BAC6,
        GROUP_NAME,
        "count_rust_input_select_textarea_keygen_15a9516fd274bac6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_15a9516fd274bac6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_15a9516fd274bac6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_15a9516fd274bac6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_15a9516fd274bac6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_15a9516fd274bac6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_15a9516fd274bac6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_15a9516fd274bac6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_15a9516fd274bac6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_15a9516fd274bac6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_15a9516fd274bac6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_15a9516fd274bac6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_15a9516fd274bac6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_15a9516fd274bac6)]
    fn rust_15a9516fd274bac6(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_15a9516fd274bac6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_15a9516fd274bac6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_15A9516FD274BAC6,
        GROUP_NAME,
        "count_rust_input_select_textarea_keygen_15a9516fd274bac6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_15a9516fd274bac6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_15a9516fd274bac6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_15a9516fd274bac6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_15a9516fd274bac6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_15a9516fd274bac6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_15a9516fd274bac6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_15a9516fd274bac6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_15a9516fd274bac6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_15a9516fd274bac6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_15a9516fd274bac6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_15a9516fd274bac6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_15a9516fd274bac6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_15a9516fd274bac6)]
    fn reference_15a9516fd274bac6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_15a9516fd274bac6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3297364f587864b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3297364F587864B1,
        GROUP_NAME,
        "count_rust_boolean_number_string_undefi_3297364f587864b1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3297364f587864b1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3297364f587864b1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3297364f587864b1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3297364f587864b1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3297364f587864b1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3297364f587864b1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3297364f587864b1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3297364f587864b1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3297364f587864b1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3297364f587864b1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3297364f587864b1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3297364f587864b1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3297364f587864b1)]
    fn rust_3297364f587864b1(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3297364f587864b1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3297364f587864b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3297364F587864B1,
        GROUP_NAME,
        "count_rust_boolean_number_string_undefi_3297364f587864b1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3297364f587864b1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3297364f587864b1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3297364f587864b1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3297364f587864b1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3297364f587864b1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3297364f587864b1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3297364f587864b1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3297364f587864b1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3297364f587864b1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3297364f587864b1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3297364f587864b1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3297364f587864b1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3297364f587864b1)]
    fn reference_3297364f587864b1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3297364f587864b1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6141a14a7a496089(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6141A14A7A496089,
        GROUP_NAME,
        "count_rust_input_select_textarea_button_6141a14a7a496089"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6141a14a7a496089)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6141a14a7a496089)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6141a14a7a496089)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6141a14a7a496089)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6141a14a7a496089)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6141a14a7a496089)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6141a14a7a496089)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6141a14a7a496089)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6141a14a7a496089)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6141a14a7a496089)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6141a14a7a496089)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6141a14a7a496089)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6141a14a7a496089)]
    fn rust_6141a14a7a496089(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6141a14a7a496089"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6141a14a7a496089(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6141A14A7A496089,
        GROUP_NAME,
        "count_rust_input_select_textarea_button_6141a14a7a496089"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6141a14a7a496089)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6141a14a7a496089)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6141a14a7a496089)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6141a14a7a496089)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6141a14a7a496089)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6141a14a7a496089)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6141a14a7a496089)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6141a14a7a496089)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6141a14a7a496089)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6141a14a7a496089)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6141a14a7a496089)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6141a14a7a496089)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6141a14a7a496089)]
    fn reference_6141a14a7a496089(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6141a14a7a496089"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a74877aa572aa780(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A74877AA572AA780,
        GROUP_NAME,
        "count_rust_program_blockstatement_stati_a74877aa572aa780"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a74877aa572aa780)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a74877aa572aa780)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a74877aa572aa780)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a74877aa572aa780)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a74877aa572aa780)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a74877aa572aa780)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a74877aa572aa780)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a74877aa572aa780)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a74877aa572aa780)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a74877aa572aa780)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a74877aa572aa780)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a74877aa572aa780)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a74877aa572aa780)]
    fn rust_a74877aa572aa780(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a74877aa572aa780"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a74877aa572aa780(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A74877AA572AA780,
        GROUP_NAME,
        "count_rust_program_blockstatement_stati_a74877aa572aa780"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a74877aa572aa780)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a74877aa572aa780)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a74877aa572aa780)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a74877aa572aa780)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a74877aa572aa780)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a74877aa572aa780)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a74877aa572aa780)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a74877aa572aa780)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a74877aa572aa780)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a74877aa572aa780)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a74877aa572aa780)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a74877aa572aa780)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a74877aa572aa780)]
    fn reference_a74877aa572aa780(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a74877aa572aa780"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6123bfdeb123c94b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6123BFDEB123C94B,
        GROUP_NAME,
        "count_rust_element_image_cross_fade_6123bfdeb123c94b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6123bfdeb123c94b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6123bfdeb123c94b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6123bfdeb123c94b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6123bfdeb123c94b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6123bfdeb123c94b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6123bfdeb123c94b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6123bfdeb123c94b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6123bfdeb123c94b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6123bfdeb123c94b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6123bfdeb123c94b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6123bfdeb123c94b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6123bfdeb123c94b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6123bfdeb123c94b)]
    fn rust_6123bfdeb123c94b(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6123bfdeb123c94b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6123bfdeb123c94b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6123BFDEB123C94B,
        GROUP_NAME,
        "count_rust_element_image_cross_fade_6123bfdeb123c94b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6123bfdeb123c94b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6123bfdeb123c94b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6123bfdeb123c94b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6123bfdeb123c94b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6123bfdeb123c94b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6123bfdeb123c94b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6123bfdeb123c94b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6123bfdeb123c94b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6123bfdeb123c94b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6123bfdeb123c94b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6123bfdeb123c94b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6123bfdeb123c94b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6123bfdeb123c94b)]
    fn reference_6123bfdeb123c94b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6123bfdeb123c94b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ec06ca08de71bcb5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EC06CA08DE71BCB5,
        GROUP_NAME,
        "count_rust_vector_matrix_quaternion_eul_ec06ca08de71bcb5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ec06ca08de71bcb5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ec06ca08de71bcb5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ec06ca08de71bcb5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ec06ca08de71bcb5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ec06ca08de71bcb5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ec06ca08de71bcb5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ec06ca08de71bcb5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ec06ca08de71bcb5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ec06ca08de71bcb5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ec06ca08de71bcb5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ec06ca08de71bcb5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ec06ca08de71bcb5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ec06ca08de71bcb5)]
    fn rust_ec06ca08de71bcb5(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ec06ca08de71bcb5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ec06ca08de71bcb5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EC06CA08DE71BCB5,
        GROUP_NAME,
        "count_rust_vector_matrix_quaternion_eul_ec06ca08de71bcb5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ec06ca08de71bcb5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ec06ca08de71bcb5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ec06ca08de71bcb5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ec06ca08de71bcb5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ec06ca08de71bcb5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ec06ca08de71bcb5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ec06ca08de71bcb5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ec06ca08de71bcb5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ec06ca08de71bcb5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ec06ca08de71bcb5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ec06ca08de71bcb5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ec06ca08de71bcb5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ec06ca08de71bcb5)]
    fn reference_ec06ca08de71bcb5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ec06ca08de71bcb5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8045164dcd60e68b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8045164DCD60E68B,
        GROUP_NAME,
        "count_rust_submit_button_image_reset_8045164dcd60e68b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8045164dcd60e68b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8045164dcd60e68b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8045164dcd60e68b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8045164dcd60e68b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8045164dcd60e68b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8045164dcd60e68b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8045164dcd60e68b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8045164dcd60e68b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8045164dcd60e68b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8045164dcd60e68b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8045164dcd60e68b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8045164dcd60e68b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8045164dcd60e68b)]
    fn rust_8045164dcd60e68b(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8045164dcd60e68b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8045164dcd60e68b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8045164DCD60E68B,
        GROUP_NAME,
        "count_rust_submit_button_image_reset_8045164dcd60e68b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8045164dcd60e68b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8045164dcd60e68b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8045164dcd60e68b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8045164dcd60e68b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8045164dcd60e68b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8045164dcd60e68b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8045164dcd60e68b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8045164dcd60e68b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8045164dcd60e68b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8045164dcd60e68b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8045164dcd60e68b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8045164dcd60e68b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8045164dcd60e68b)]
    fn reference_8045164dcd60e68b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8045164dcd60e68b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bd28d8ab7bb406eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BD28D8AB7BB406EB,
        GROUP_NAME,
        "count_rust_jsxelement_regularexpression_bd28d8ab7bb406eb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bd28d8ab7bb406eb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bd28d8ab7bb406eb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bd28d8ab7bb406eb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bd28d8ab7bb406eb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bd28d8ab7bb406eb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bd28d8ab7bb406eb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bd28d8ab7bb406eb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bd28d8ab7bb406eb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bd28d8ab7bb406eb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bd28d8ab7bb406eb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bd28d8ab7bb406eb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bd28d8ab7bb406eb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bd28d8ab7bb406eb)]
    fn rust_bd28d8ab7bb406eb(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bd28d8ab7bb406eb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bd28d8ab7bb406eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BD28D8AB7BB406EB,
        GROUP_NAME,
        "count_rust_jsxelement_regularexpression_bd28d8ab7bb406eb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bd28d8ab7bb406eb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bd28d8ab7bb406eb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bd28d8ab7bb406eb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bd28d8ab7bb406eb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bd28d8ab7bb406eb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bd28d8ab7bb406eb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bd28d8ab7bb406eb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bd28d8ab7bb406eb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bd28d8ab7bb406eb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bd28d8ab7bb406eb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bd28d8ab7bb406eb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bd28d8ab7bb406eb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bd28d8ab7bb406eb)]
    fn reference_bd28d8ab7bb406eb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bd28d8ab7bb406eb"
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
                criterion::BenchmarkId::new(RUST_3C71792E52BEC8D9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3c71792e52bec8d9(regime);
                    bencher.iter(|| rust_3c71792e52bec8d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3C71792E52BEC8D9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3c71792e52bec8d9(regime);
                    bencher.iter(|| reference_3c71792e52bec8d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FEDD526C47E72134.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fedd526c47e72134(regime);
                    bencher.iter(|| rust_fedd526c47e72134(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FEDD526C47E72134.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fedd526c47e72134(regime);
                    bencher.iter(|| reference_fedd526c47e72134(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A57316BE31EC2BF1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a57316be31ec2bf1(regime);
                    bencher.iter(|| rust_a57316be31ec2bf1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A57316BE31EC2BF1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a57316be31ec2bf1(regime);
                    bencher.iter(|| reference_a57316be31ec2bf1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CB3E1124DA0A5E32.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cb3e1124da0a5e32(regime);
                    bencher.iter(|| rust_cb3e1124da0a5e32(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CB3E1124DA0A5E32.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cb3e1124da0a5e32(regime);
                    bencher.iter(|| reference_cb3e1124da0a5e32(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FE199675CF17894C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fe199675cf17894c(regime);
                    bencher.iter(|| rust_fe199675cf17894c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FE199675CF17894C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fe199675cf17894c(regime);
                    bencher.iter(|| reference_fe199675cf17894c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C041E6F10706919D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c041e6f10706919d(regime);
                    bencher.iter(|| rust_c041e6f10706919d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C041E6F10706919D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c041e6f10706919d(regime);
                    bencher.iter(|| reference_c041e6f10706919d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_96C0C735C290F77D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_96c0c735c290f77d(regime);
                    bencher.iter(|| rust_96c0c735c290f77d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_96C0C735C290F77D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_96c0c735c290f77d(regime);
                    bencher.iter(|| reference_96c0c735c290f77d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_48FBE9E9E5B06A76.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_48fbe9e9e5b06a76(regime);
                    bencher.iter(|| rust_48fbe9e9e5b06a76(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_48FBE9E9E5B06A76.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_48fbe9e9e5b06a76(regime);
                    bencher.iter(|| reference_48fbe9e9e5b06a76(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ECE3438D5881EE98.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ece3438d5881ee98(regime);
                    bencher.iter(|| rust_ece3438d5881ee98(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ECE3438D5881EE98.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ece3438d5881ee98(regime);
                    bencher.iter(|| reference_ece3438d5881ee98(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2054FE1D11947C2C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2054fe1d11947c2c(regime);
                    bencher.iter(|| rust_2054fe1d11947c2c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2054FE1D11947C2C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2054fe1d11947c2c(regime);
                    bencher.iter(|| reference_2054fe1d11947c2c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3C67DB589F452076.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3c67db589f452076(regime);
                    bencher.iter(|| rust_3c67db589f452076(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3C67DB589F452076.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3c67db589f452076(regime);
                    bencher.iter(|| reference_3c67db589f452076(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_461431FA14584940.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_461431fa14584940(regime);
                    bencher.iter(|| rust_461431fa14584940(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_461431FA14584940.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_461431fa14584940(regime);
                    bencher.iter(|| reference_461431fa14584940(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4B996B8B64DADE16.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4b996b8b64dade16(regime);
                    bencher.iter(|| rust_4b996b8b64dade16(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4B996B8B64DADE16.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4b996b8b64dade16(regime);
                    bencher.iter(|| reference_4b996b8b64dade16(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4E148A33F7A27AEA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4e148a33f7a27aea(regime);
                    bencher.iter(|| rust_4e148a33f7a27aea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4E148A33F7A27AEA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4e148a33f7a27aea(regime);
                    bencher.iter(|| reference_4e148a33f7a27aea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CC78BC41770F3732.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cc78bc41770f3732(regime);
                    bencher.iter(|| rust_cc78bc41770f3732(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CC78BC41770F3732.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cc78bc41770f3732(regime);
                    bencher.iter(|| reference_cc78bc41770f3732(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D31287B1380AA494.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d31287b1380aa494(regime);
                    bencher.iter(|| rust_d31287b1380aa494(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D31287B1380AA494.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d31287b1380aa494(regime);
                    bencher.iter(|| reference_d31287b1380aa494(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E029878C2358B51B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e029878c2358b51b(regime);
                    bencher.iter(|| rust_e029878c2358b51b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E029878C2358B51B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e029878c2358b51b(regime);
                    bencher.iter(|| reference_e029878c2358b51b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_21F3EF79C392256F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_21f3ef79c392256f(regime);
                    bencher.iter(|| rust_21f3ef79c392256f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_21F3EF79C392256F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_21f3ef79c392256f(regime);
                    bencher.iter(|| reference_21f3ef79c392256f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5B7A6D01077E045E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5b7a6d01077e045e(regime);
                    bencher.iter(|| rust_5b7a6d01077e045e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5B7A6D01077E045E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5b7a6d01077e045e(regime);
                    bencher.iter(|| reference_5b7a6d01077e045e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CFD78B0203C9EAB3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cfd78b0203c9eab3(regime);
                    bencher.iter(|| rust_cfd78b0203c9eab3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CFD78B0203C9EAB3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cfd78b0203c9eab3(regime);
                    bencher.iter(|| reference_cfd78b0203c9eab3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3E593A056FD6E4AE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3e593a056fd6e4ae(regime);
                    bencher.iter(|| rust_3e593a056fd6e4ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3E593A056FD6E4AE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3e593a056fd6e4ae(regime);
                    bencher.iter(|| reference_3e593a056fd6e4ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_80A55C32D1A00CDB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_80a55c32d1a00cdb(regime);
                    bencher.iter(|| rust_80a55c32d1a00cdb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_80A55C32D1A00CDB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_80a55c32d1a00cdb(regime);
                    bencher.iter(|| reference_80a55c32d1a00cdb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CAC582F9A55511CA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cac582f9a55511ca(regime);
                    bencher.iter(|| rust_cac582f9a55511ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CAC582F9A55511CA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cac582f9a55511ca(regime);
                    bencher.iter(|| reference_cac582f9a55511ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B0975F9BAE6A6910.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b0975f9bae6a6910(regime);
                    bencher.iter(|| rust_b0975f9bae6a6910(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B0975F9BAE6A6910.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b0975f9bae6a6910(regime);
                    bencher.iter(|| reference_b0975f9bae6a6910(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_15A9516FD274BAC6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_15a9516fd274bac6(regime);
                    bencher.iter(|| rust_15a9516fd274bac6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_15A9516FD274BAC6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_15a9516fd274bac6(regime);
                    bencher.iter(|| reference_15a9516fd274bac6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3297364F587864B1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3297364f587864b1(regime);
                    bencher.iter(|| rust_3297364f587864b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3297364F587864B1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3297364f587864b1(regime);
                    bencher.iter(|| reference_3297364f587864b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6141A14A7A496089.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6141a14a7a496089(regime);
                    bencher.iter(|| rust_6141a14a7a496089(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6141A14A7A496089.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6141a14a7a496089(regime);
                    bencher.iter(|| reference_6141a14a7a496089(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A74877AA572AA780.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a74877aa572aa780(regime);
                    bencher.iter(|| rust_a74877aa572aa780(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A74877AA572AA780.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a74877aa572aa780(regime);
                    bencher.iter(|| reference_a74877aa572aa780(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6123BFDEB123C94B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6123bfdeb123c94b(regime);
                    bencher.iter(|| rust_6123bfdeb123c94b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6123BFDEB123C94B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6123bfdeb123c94b(regime);
                    bencher.iter(|| reference_6123bfdeb123c94b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EC06CA08DE71BCB5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ec06ca08de71bcb5(regime);
                    bencher.iter(|| rust_ec06ca08de71bcb5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EC06CA08DE71BCB5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ec06ca08de71bcb5(regime);
                    bencher.iter(|| reference_ec06ca08de71bcb5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8045164DCD60E68B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8045164dcd60e68b(regime);
                    bencher.iter(|| rust_8045164dcd60e68b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8045164DCD60E68B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8045164dcd60e68b(regime);
                    bencher.iter(|| reference_8045164dcd60e68b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BD28D8AB7BB406EB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bd28d8ab7bb406eb(regime);
                    bencher.iter(|| rust_bd28d8ab7bb406eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BD28D8AB7BB406EB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bd28d8ab7bb406eb(regime);
                    bencher.iter(|| reference_bd28d8ab7bb406eb(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_3C71792E52BEC8D9 , REFERENCE_3C71792E52BEC8D9 , RUST_FEDD526C47E72134 , REFERENCE_FEDD526C47E72134 , RUST_A57316BE31EC2BF1 , REFERENCE_A57316BE31EC2BF1 , RUST_CB3E1124DA0A5E32 , REFERENCE_CB3E1124DA0A5E32 , RUST_FE199675CF17894C , REFERENCE_FE199675CF17894C , RUST_C041E6F10706919D , REFERENCE_C041E6F10706919D , RUST_96C0C735C290F77D , REFERENCE_96C0C735C290F77D , RUST_48FBE9E9E5B06A76 , REFERENCE_48FBE9E9E5B06A76 , RUST_ECE3438D5881EE98 , REFERENCE_ECE3438D5881EE98 , RUST_2054FE1D11947C2C , REFERENCE_2054FE1D11947C2C , RUST_3C67DB589F452076 , REFERENCE_3C67DB589F452076 , RUST_461431FA14584940 , REFERENCE_461431FA14584940 , RUST_4B996B8B64DADE16 , REFERENCE_4B996B8B64DADE16 , RUST_4E148A33F7A27AEA , REFERENCE_4E148A33F7A27AEA , RUST_CC78BC41770F3732 , REFERENCE_CC78BC41770F3732 , RUST_D31287B1380AA494 , REFERENCE_D31287B1380AA494 , RUST_E029878C2358B51B , REFERENCE_E029878C2358B51B , RUST_21F3EF79C392256F , REFERENCE_21F3EF79C392256F , RUST_5B7A6D01077E045E , REFERENCE_5B7A6D01077E045E , RUST_CFD78B0203C9EAB3 , REFERENCE_CFD78B0203C9EAB3 , RUST_3E593A056FD6E4AE , REFERENCE_3E593A056FD6E4AE , RUST_80A55C32D1A00CDB , REFERENCE_80A55C32D1A00CDB , RUST_CAC582F9A55511CA , REFERENCE_CAC582F9A55511CA , RUST_B0975F9BAE6A6910 , REFERENCE_B0975F9BAE6A6910 , RUST_15A9516FD274BAC6 , REFERENCE_15A9516FD274BAC6 , RUST_3297364F587864B1 , REFERENCE_3297364F587864B1 , RUST_6141A14A7A496089 , REFERENCE_6141A14A7A496089 , RUST_A74877AA572AA780 , REFERENCE_A74877AA572AA780 , RUST_6123BFDEB123C94B , REFERENCE_6123BFDEB123C94B , RUST_EC06CA08DE71BCB5 , REFERENCE_EC06CA08DE71BCB5 , RUST_8045164DCD60E68B , REFERENCE_8045164DCD60E68B , RUST_BD28D8AB7BB406EB , REFERENCE_BD28D8AB7BB406EB] , } , } ,);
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
