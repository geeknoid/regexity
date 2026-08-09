//! Count workloads for related rust expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_rust_alternation_unicode_anchored_001";
regexity::regex!(
    Native0,
    "^(?P<libc>(?:many|musl))linux_(?:\\d+)_(?:\\d+)_(?P<arch>.+)$",
    dialect = Rust
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Native1, "^(http|https)://.*\\{\\}.*$", dialect = Rust);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Native2,
    "^(global\\.json|Directory\\.Build\\.props|.*\\.(csproj|fsproj|vbproj|sln))$",
    dialect = Rust
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Native3,
    "^(?P<cat>error|warning|message) TS(?P<code>\\d+): (?P<msg>.*)$",
    dialect = Rust
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Native4,
    "^(icon|apple-icon|opengraph-image|twitter-image)(\\d+)$",
    dialect = Rust
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Native5,
    "^(iphone|watch|appletv|osmeta-).*$",
    dialect = Rust
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Native6,
    "^(macosx|iphone|watch|appletv|osmeta-).*$",
    dialect = Rust
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Native7,
    "^\\s+(?:(?:class|def|async def)\\s|@)",
    dialect = Rust
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Native8, "^[\\d.]+(?:deg|grad|rad|turn)$", dialect = Rust);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Native9, "(?i)^#{1,6}\\s+(tasks|todos)\\s*$", dialect = Rust);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Native10,
    "^[[:space:]]*---[[:space:]]*(\\r?\\n(?s).*?(?-s))---[[:space:]]*(?:$|(?:\\r?\\n((?s).*(?-s))$))",
    dialect = Rust
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Native11,
    "^[[:space:]]*\\+\\+\\+[[:space:]]*(\\r?\\n(?s).*?(?-s))\\+\\+\\+[[:space:]]*(?:$|(?:\\r?\\n((?s).*(?-s))$))",
    dialect = Rust
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Native12, "(?s)^\\s*(#|@)__PURE__(?:\\s|$)", dialect = Rust);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Native13,
    "^\\s*((?:\\w|\\.|-)+)\\s+((?:\\w|\\.|-)+)\\s+((?:\\w|\\.|-)+)\\s+((?:\\w|\\.|-)+)\\s*$",
    dialect = Rust
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Native14, "^\\s*(\\d\\.|\\-|\\*|\\d\\))\\s+", dialect = Rust);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Native15,
    "(?i)^\\s*(<!DOCTYPE|<html|<body|<div|<p[\\s>]|<table|<h[1-6][\\s>])",
    dialect = Rust
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Native16,
    "^\\s*[A-Za-z_][A-Za-z0-9_.]*(?:Error|Exception):",
    dialect = Rust
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Native17,
    "^\\s*[0-9]{2,6}\\s+([0-9]{3,6})\\s+[0-9]{2,6}(?:\\s|$)",
    dialect = Rust
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Native18,
    "^\\s*(?:\\$|let |const |var )?([A-Za-z_][A-Za-z0-9_]*)\\s*([.+]?)=[^=]",
    dialect = Rust
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Native19, "(?i)^.*\\.(jpg|png)$", dialect = Rust);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Native20,
    "(?i)^.*\\.(jpg|jpeg|png|gif|webp)$",
    dialect = Rust
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Native21,
    "(?s)^\\s*@(returns?|throws|exception)\\b(.*)$",
    dialect = Rust
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Native22,
    "^\\s*@(constructor|class|ignore|internal|public|private|protected|readonly|experimental)",
    dialect = Rust
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Native23,
    "(?s)^\\s*@(category|group|see|example|tags|since|priority|summary|description)(?:\\s+(.+))",
    dialect = Rust
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Native24,
    "^\\s*<(?:html|head|body|title|meta|link|span|div|img|ul|ol|[ap!?])",
    dialect = Rust
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Native25, "^-?(.[0-9]+ | [0-9]+.[0-9]*)$", dialect = Rust);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Native26,
    "(?x)\n        ^\n        (?:https://|git@)? # Support both HTTPS and SSH URLs, SSH URLs optionally omitting the git@\n        codeberg\\.org\n        [:/]              # This separator differs between SSH and HTTPS URLs\n        ([^/]+)           # Capture the user/org name\n        /\n        (.+?)             # Capture the repo name (lazy to avoid consuming '.git' if present)\n        (?:\\.git)?        # Non-capturing group to consume '.git' if present\n        $\n        ",
    dialect = Rust
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Native27,
    "(?x)\n        ^\n        (?:https://|git@)? # Support both HTTPS and SSH URLs, SSH URLs optionally omitting the git@\n        git\\.sr\\.ht\n        [:/]              # This separator differs between SSH and HTTPS URLs\n        ~([^/]+)          # Capture the username\n        /\n        (.+)             # Capture the repo name\n        $\n        ",
    dialect = Rust
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Native28,
    "^process (\\d+) (still waiting for|acquired) (\\w+) on (.+?) after ([\\d.]+) ms$",
    dialect = Rust
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Native29, "^\\[(\\S+)\\](?:\\.(\\S+)|\\s|)$", dialect = Rust);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Native30, "^\\+\\+\\+ (b/(.+)|/dev/null)$", dialect = Rust);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Native31, "^--- (a/(.+)|/dev/null)$", dialect = Rust);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 9485usize,
        id: "8e1c8bf4ffd234eb",
        pattern: "^(?P<libc>(?:many|musl))linux_(?:\\d+)_(?:\\d+)_(?P<arch>.+)$",
        engine: "Rust regex",
        url: "https://github.com/PyO3/maturin/blob/479658ad9bce22c6e4955b2e47182111c166e37c/src/target/legacy_py.rs#L19",
        dialect: "rust",
        native: Some(native_count_0),
        rust: Some(native_count_0),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 10189usize,
        id: "2b2f4168213f3677",
        pattern: "^(http|https)://.*\\{\\}.*$",
        engine: "Rust regex",
        url: "https://github.com/jdx/mise/blob/1b78447a2850cd245dcf1636ebd699fc09cdc989/src/backend/pipx.rs#L755",
        dialect: "rust",
        native: Some(native_count_1),
        rust: Some(native_count_1),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 14425usize,
        id: "e0da2d0af4b62d6c",
        pattern: "^(global\\.json|Directory\\.Build\\.props|.*\\.(csproj|fsproj|vbproj|sln))$",
        engine: "Rust regex",
        url: "https://github.com/gusquadri/zed/blob/42e7811d4536ea284078d5461bbd45fd0b589dd8/crates/client/src/telemetry.rs#L99",
        dialect: "rust",
        native: Some(native_count_2),
        rust: Some(native_count_2),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 14060usize,
        id: "30e8ba6841934310",
        pattern: "^(?P<cat>error|warning|message) TS(?P<code>\\d+): (?P<msg>.*)$",
        engine: "Rust regex",
        url: "https://github.com/denoland/deno/blob/1aa88c0388ba56970ec1bc7e8196bf688cb22ac9/cli/tsc/native.rs#L250",
        dialect: "rust",
        native: Some(native_count_3),
        rust: Some(native_count_3),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 14142usize,
        id: "969a4cd024bbf16a",
        pattern: "^(icon|apple-icon|opengraph-image|twitter-image)(\\d+)$",
        engine: "Rust regex",
        url: "https://github.com/vercel/next.js/blob/7421a868ad7eb878efcaa27cbc280b39e72ed757/crates/next-core/src/next_app/metadata/mod.rs#L36",
        dialect: "rust",
        native: Some(native_count_4),
        rust: Some(native_count_4),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 10207usize,
        id: "bbf8b53b3e0dc7f8",
        pattern: "^(iphone|watch|appletv|osmeta-).*$",
        engine: "Rust regex",
        url: "https://github.com/facebook/buck2/blob/6200659522f23add84a9cd842e6689ba7556caca/app/buck2_core/src/provider/flavors.rs#L34",
        dialect: "rust",
        native: Some(native_count_5),
        rust: Some(native_count_5),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 10226usize,
        id: "eeaddaf066646cab",
        pattern: "^(macosx|iphone|watch|appletv|osmeta-).*$",
        engine: "Rust regex",
        url: "https://github.com/facebook/buck2/blob/6200659522f23add84a9cd842e6689ba7556caca/app/buck2_core/src/provider/flavors.rs#L32",
        dialect: "rust",
        native: Some(native_count_6),
        rust: Some(native_count_6),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 14701usize,
        id: "4f77a6f569e7cb0c",
        pattern: "^\\s+(?:(?:class|def|async def)\\s|@)",
        engine: "Rust regex",
        url: "https://github.com/astral-sh/ruff/blob/917c6269546b5293cb9c873754f1531e800d842e/crates/ruff_linter/src/rules/pydocstyle/rules/blank_before_after_function.rs#L117",
        dialect: "rust",
        native: Some(native_count_7),
        rust: Some(native_count_7),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 11248usize,
        id: "59cfc1b694880464",
        pattern: "^[\\d.]+(?:deg|grad|rad|turn)$",
        engine: "Rust regex",
        url: "https://github.com/biomejs/biome/blob/e2fc03669886732ac9c768aa00f3ffae46241848/crates/biome_css_analyze/src/lint/correctness/no_invalid_direction_in_linear_gradient.rs#L67",
        dialect: "rust",
        native: Some(native_count_8),
        rust: Some(native_count_8),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 14793usize,
        id: "b793bb3bbece9c85",
        pattern: "(?i)^#{1,6}\\s+(tasks|todos)\\s*$",
        engine: "Rust regex",
        url: "https://github.com/LucaNerlich/obsidian-daily-qs/blob/23932f6e0487fab372cb90022b12dbd5cc9033b5/src/todos.rs#L20",
        dialect: "rust",
        native: Some(native_count_9),
        rust: Some(native_count_9),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 11225usize,
        id: "6e858c91830d2820",
        pattern: "^[[:space:]]*---[[:space:]]*(\\r?\\n(?s).*?(?-s))---[[:space:]]*(?:$|(?:\\r?\\n((?s).*(?-s))$))",
        engine: "Rust regex",
        url: "https://github.com/getzola/zola/blob/5835ee8ea605ae7bc6a8dba28f032233a6c00b43/components/content/src/front_matter/split.rs#L18",
        dialect: "rust",
        native: Some(native_count_10),
        rust: Some(native_count_10),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 11226usize,
        id: "9df161b8b0dc6a56",
        pattern: "^[[:space:]]*\\+\\+\\+[[:space:]]*(\\r?\\n(?s).*?(?-s))\\+\\+\\+[[:space:]]*(?:$|(?:\\r?\\n((?s).*(?-s))$))",
        engine: "Rust regex",
        url: "https://github.com/getzola/zola/blob/5835ee8ea605ae7bc6a8dba28f032233a6c00b43/components/content/src/front_matter/split.rs#L12",
        dialect: "rust",
        native: Some(native_count_11),
        rust: Some(native_count_11),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 1730usize,
        id: "5f51f410f84ed110",
        pattern: "(?s)^\\s*(#|@)__PURE__(?:\\s|$)",
        engine: "Rust regex",
        url: "https://github.com/web-infra-dev/rspack/blob/19f07b50cccabb05ec3eae47c79fb4d0a6889d11/crates/rspack_plugin_javascript/src/parser_plugin/side_effects_parser_plugin.rs#L26",
        dialect: "rust",
        native: Some(native_count_12),
        rust: Some(native_count_12),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 14018usize,
        id: "fe16486698903e3b",
        pattern: "^\\s*((?:\\w|\\.|-)+)\\s+((?:\\w|\\.|-)+)\\s+((?:\\w|\\.|-)+)\\s+((?:\\w|\\.|-)+)\\s*$",
        engine: "Rust regex",
        url: "https://github.com/vercel/next.js/blob/7421a868ad7eb878efcaa27cbc280b39e72ed757/turbopack/crates/turbopack-image/src/process/svg.rs#L37",
        dialect: "rust",
        native: Some(native_count_13),
        rust: Some(native_count_13),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 14012usize,
        id: "988081b62495ae3d",
        pattern: "^\\s*(\\d\\.|\\-|\\*|\\d\\))\\s+",
        engine: "Rust regex",
        url: "https://github.com/rust-lang/rust/blob/6bb812b714cce8e08864b7b569303f25ab08eaad/src/doc/rustc-dev-guide/ci/sembr/src/main.rs#L30",
        dialect: "rust",
        native: Some(native_count_14),
        rust: Some(native_count_14),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 14598usize,
        id: "5f0945b804a6dbd3",
        pattern: "(?i)^\\s*(<!DOCTYPE|<html|<body|<div|<p[\\s>]|<table|<h[1-6][\\s>])",
        engine: "Rust regex",
        url: "https://github.com/MAQSOODAWANhaha/KnowledgeBrain/blob/eab724becb44119bea82cf250a0983b7a98b9ff8/crates/knowledge/src/enrichment/ocr.rs#L10",
        dialect: "rust",
        native: Some(native_count_15),
        rust: Some(native_count_15),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 14039usize,
        id: "59d92ec4b2eaed2f",
        pattern: "^\\s*[A-Za-z_][A-Za-z0-9_.]*(?:Error|Exception):",
        engine: "Rust regex",
        url: "https://github.com/rtk-ai/rtk/blob/a93d63b9b99fbbdded5ce22cb83b9bc032b5b2a5/src/cmds/python/uv_cmd.rs#L22",
        dialect: "rust",
        native: Some(native_count_16),
        rust: Some(native_count_16),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 14591usize,
        id: "33b30395828d319b",
        pattern: "^\\s*[0-9]{2,6}\\s+([0-9]{3,6})\\s+[0-9]{2,6}(?:\\s|$)",
        engine: "Rust regex",
        url: "https://github.com/Endle/beanbeaver-core/blob/9e5ec225c24611bb62ad28c8a8ba47ae05da3628/crates/receipt-core/src/merchant_details.rs#L103",
        dialect: "rust",
        native: Some(native_count_17),
        rust: Some(native_count_17),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 14619usize,
        id: "b1103ecc4b85327f",
        pattern: "^\\s*(?:\\$|let |const |var )?([A-Za-z_][A-Za-z0-9_]*)\\s*([.+]?)=[^=]",
        engine: "Rust regex",
        url: "https://github.com/IBMark/verum/blob/c5e5a83dfdf85ed8d8dc21cd42c285a09201833c/crates/verum-lumen/src/taint.rs#L264",
        dialect: "rust",
        native: Some(native_count_18),
        rust: Some(native_count_18),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 14600usize,
        id: "6215bf6b0c891fab",
        pattern: "(?i)^.*\\.(jpg|png)$",
        engine: "Rust regex",
        url: "https://github.com/goodpeanuts/lunirelust/blob/64b3ba8541e6b43c71ae7b2dab290e6e6fd6d4aa/src/common/config.rs#L229",
        dialect: "rust",
        native: Some(native_count_19),
        rust: Some(native_count_19),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 14599usize,
        id: "8a754c9037b84727",
        pattern: "(?i)^.*\\.(jpg|jpeg|png|gif|webp)$",
        engine: "Rust regex",
        url: "https://github.com/goodpeanuts/lunirelust/blob/64b3ba8541e6b43c71ae7b2dab290e6e6fd6d4aa/src/common/config.rs#L126",
        dialect: "rust",
        native: Some(native_count_20),
        rust: Some(native_count_20),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 1740usize,
        id: "9475396b6d702723",
        pattern: "(?s)^\\s*@(returns?|throws|exception)\\b(.*)$",
        engine: "Rust regex",
        url: "https://github.com/denoland/deno_doc/blob/3f60f02414ba3e4087fd4d36e110c6fa1ee5bf41/src/js_doc.rs#L39",
        dialect: "rust",
        native: Some(native_count_21),
        rust: Some(native_count_21),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 12150usize,
        id: "3167a58b36627372",
        pattern: "^\\s*@(constructor|class|ignore|internal|public|private|protected|readonly|experimental)",
        engine: "Rust regex",
        url: "https://github.com/denoland/deno_doc/blob/3f60f02414ba3e4087fd4d36e110c6fa1ee5bf41/src/js_doc.rs#L18",
        dialect: "rust",
        native: Some(native_count_22),
        rust: Some(native_count_22),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 1736usize,
        id: "1b158d1c9f34cec9",
        pattern: "(?s)^\\s*@(category|group|see|example|tags|since|priority|summary|description)(?:\\s+(.+))",
        engine: "Rust regex",
        url: "https://github.com/denoland/deno_doc/blob/3f60f02414ba3e4087fd4d36e110c6fa1ee5bf41/src/js_doc.rs#L22",
        dialect: "rust",
        native: Some(native_count_23),
        rust: Some(native_count_23),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 12138usize,
        id: "1e0c2fd00b128635",
        pattern: "^\\s*<(?:html|head|body|title|meta|link|span|div|img|ul|ol|[ap!?])",
        engine: "Rust regex",
        url: "https://github.com/medialab/xan/blob/60a89e5e2644400dec0f227f0d75ef3962ef92ed/src/cmd/scrape.rs#L226",
        dialect: "rust",
        native: Some(native_count_24),
        rust: Some(native_count_24),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 10335usize,
        id: "39c78610e415ebcc",
        pattern: "^-?(.[0-9]+ | [0-9]+.[0-9]*)$",
        engine: "Rust regex",
        url: "https://github.com/facebook/buck2/blob/6200659522f23add84a9cd842e6689ba7556caca/app/buck2_cmd_query_server/src/dot.rs#L106",
        dialect: "rust",
        native: Some(native_count_25),
        rust: Some(native_count_25),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 14273usize,
        id: "5d729d0972f02402",
        pattern: "(?x)\n        ^\n        (?:https://|git@)? # Support both HTTPS and SSH URLs, SSH URLs optionally omitting the git@\n        codeberg\\.org\n        [:/]              # This separator differs between SSH and HTTPS URLs\n        ([^/]+)           # Capture the user/org name\n        /\n        (.+?)             # Capture the repo name (lazy to avoid consuming '.git' if present)\n        (?:\\.git)?        # Non-capturing group to consume '.git' if present\n        $\n        ",
        engine: "Rust regex",
        url: "https://github.com/dandavison/delta/blob/95a0e224f55ccfdf3a7d1278fdea98a3edb9fbf4/src/git_config/remote.rs#L86",
        dialect: "rust",
        native: Some(native_count_26),
        rust: Some(native_count_26),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 14272usize,
        id: "858c1992ff7a9e5d",
        pattern: "(?x)\n        ^\n        (?:https://|git@)? # Support both HTTPS and SSH URLs, SSH URLs optionally omitting the git@\n        git\\.sr\\.ht\n        [:/]              # This separator differs between SSH and HTTPS URLs\n        ~([^/]+)          # Capture the username\n        /\n        (.+)             # Capture the repo name\n        $\n        ",
        engine: "Rust regex",
        url: "https://github.com/dandavison/delta/blob/95a0e224f55ccfdf3a7d1278fdea98a3edb9fbf4/src/git_config/remote.rs#L73",
        dialect: "rust",
        native: Some(native_count_27),
        rust: Some(native_count_27),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 14230usize,
        id: "f54b1bb3b65aed52",
        pattern: "^process (\\d+) (still waiting for|acquired) (\\w+) on (.+?) after ([\\d.]+) ms$",
        engine: "Rust regex",
        url: "https://github.com/PostHog/posthog/blob/bb9b07e671770c3fca26b2f1cc52a7a9000be94d/rust/pgcollector/src/logs/parse.rs#L258",
        dialect: "rust",
        native: Some(native_count_28),
        rust: Some(native_count_28),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 11903usize,
        id: "d0f0f46de8db9cfc",
        pattern: "^\\[(\\S+)\\](?:\\.(\\S+)|\\s|)$",
        engine: "Rust regex",
        url: "https://github.com/denoland/deno_doc/blob/3f60f02414ba3e4087fd4d36e110c6fa1ee5bf41/src/html/jsdoc.rs#L19",
        dialect: "rust",
        native: Some(native_count_29),
        rust: Some(native_count_29),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 14460usize,
        id: "c099e7bb51a9e04c",
        pattern: "^\\+\\+\\+ (b/(.+)|/dev/null)$",
        engine: "Rust regex",
        url: "https://github.com/diegonmarcos/cloud-u-containers/blob/df3825f078ebc0c0c3ff0747ec65d3afc00a716b/user-ai_my-ai-api/src/code/vendor/headroom/crates/headroom-core/src/transforms/diff_compressor.rs#L661",
        dialect: "rust",
        native: Some(native_count_30),
        rust: Some(native_count_30),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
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
        index: 14459usize,
        id: "d8363c12a7e5d149",
        pattern: "^--- (a/(.+)|/dev/null)$",
        engine: "Rust regex",
        url: "https://github.com/diegonmarcos/cloud-u-containers/blob/df3825f078ebc0c0c3ff0747ec65d3afc00a716b/user-ai_my-ai-api/src/code/vendor/headroom/crates/headroom-core/src/transforms/diff_compressor.rs#L656",
        dialect: "rust",
        native: Some(native_count_31),
        rust: Some(native_count_31),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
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
    fn setup_native_8e1c8bf4ffd234eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8E1C8BF4FFD234EB,
        GROUP_NAME,
        "count_rust_p_libc_many_musl_8e1c8bf4ffd234eb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8e1c8bf4ffd234eb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8e1c8bf4ffd234eb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8e1c8bf4ffd234eb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8e1c8bf4ffd234eb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8e1c8bf4ffd234eb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8e1c8bf4ffd234eb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8e1c8bf4ffd234eb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8e1c8bf4ffd234eb)]
    #[bench::space_run(args = (8usize), setup = setup_native_8e1c8bf4ffd234eb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8e1c8bf4ffd234eb)]
    #[bench::alternating(args = (10usize), setup = setup_native_8e1c8bf4ffd234eb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8e1c8bf4ffd234eb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8e1c8bf4ffd234eb)]
    fn native_8e1c8bf4ffd234eb(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8e1c8bf4ffd234eb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8e1c8bf4ffd234eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8E1C8BF4FFD234EB,
        GROUP_NAME,
        "count_rust_p_libc_many_musl_8e1c8bf4ffd234eb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8e1c8bf4ffd234eb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8e1c8bf4ffd234eb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8e1c8bf4ffd234eb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8e1c8bf4ffd234eb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8e1c8bf4ffd234eb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8e1c8bf4ffd234eb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8e1c8bf4ffd234eb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8e1c8bf4ffd234eb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8e1c8bf4ffd234eb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8e1c8bf4ffd234eb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8e1c8bf4ffd234eb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8e1c8bf4ffd234eb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8e1c8bf4ffd234eb)]
    fn reference_8e1c8bf4ffd234eb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8e1c8bf4ffd234eb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2b2f4168213f3677(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2B2F4168213F3677,
        GROUP_NAME,
        "count_rust_http_https_2b2f4168213f3677"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2b2f4168213f3677)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2b2f4168213f3677)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2b2f4168213f3677)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2b2f4168213f3677)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2b2f4168213f3677)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2b2f4168213f3677)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2b2f4168213f3677)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2b2f4168213f3677)]
    #[bench::space_run(args = (8usize), setup = setup_native_2b2f4168213f3677)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2b2f4168213f3677)]
    #[bench::alternating(args = (10usize), setup = setup_native_2b2f4168213f3677)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2b2f4168213f3677)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2b2f4168213f3677)]
    fn native_2b2f4168213f3677(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2b2f4168213f3677"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2b2f4168213f3677(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2B2F4168213F3677,
        GROUP_NAME,
        "count_rust_http_https_2b2f4168213f3677"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2b2f4168213f3677)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2b2f4168213f3677)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2b2f4168213f3677)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2b2f4168213f3677)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2b2f4168213f3677)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2b2f4168213f3677)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2b2f4168213f3677)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2b2f4168213f3677)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2b2f4168213f3677)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2b2f4168213f3677)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2b2f4168213f3677)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2b2f4168213f3677)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2b2f4168213f3677)]
    fn reference_2b2f4168213f3677(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2b2f4168213f3677"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e0da2d0af4b62d6c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E0DA2D0AF4B62D6C,
        GROUP_NAME,
        "count_rust_global_json_directory_build_e0da2d0af4b62d6c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e0da2d0af4b62d6c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e0da2d0af4b62d6c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e0da2d0af4b62d6c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e0da2d0af4b62d6c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e0da2d0af4b62d6c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e0da2d0af4b62d6c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e0da2d0af4b62d6c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e0da2d0af4b62d6c)]
    #[bench::space_run(args = (8usize), setup = setup_native_e0da2d0af4b62d6c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e0da2d0af4b62d6c)]
    #[bench::alternating(args = (10usize), setup = setup_native_e0da2d0af4b62d6c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e0da2d0af4b62d6c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e0da2d0af4b62d6c)]
    fn native_e0da2d0af4b62d6c(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e0da2d0af4b62d6c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e0da2d0af4b62d6c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E0DA2D0AF4B62D6C,
        GROUP_NAME,
        "count_rust_global_json_directory_build_e0da2d0af4b62d6c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e0da2d0af4b62d6c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e0da2d0af4b62d6c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e0da2d0af4b62d6c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e0da2d0af4b62d6c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e0da2d0af4b62d6c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e0da2d0af4b62d6c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e0da2d0af4b62d6c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e0da2d0af4b62d6c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e0da2d0af4b62d6c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e0da2d0af4b62d6c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e0da2d0af4b62d6c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e0da2d0af4b62d6c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e0da2d0af4b62d6c)]
    fn reference_e0da2d0af4b62d6c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e0da2d0af4b62d6c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_30e8ba6841934310(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_30E8BA6841934310,
        GROUP_NAME,
        "count_rust_p_cat_error_warning_30e8ba6841934310"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_30e8ba6841934310)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_30e8ba6841934310)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_30e8ba6841934310)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_30e8ba6841934310)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_30e8ba6841934310)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_30e8ba6841934310)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_30e8ba6841934310)]
    #[bench::zero_run(args = (7usize), setup = setup_native_30e8ba6841934310)]
    #[bench::space_run(args = (8usize), setup = setup_native_30e8ba6841934310)]
    #[bench::newline_run(args = (9usize), setup = setup_native_30e8ba6841934310)]
    #[bench::alternating(args = (10usize), setup = setup_native_30e8ba6841934310)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_30e8ba6841934310)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_30e8ba6841934310)]
    fn native_30e8ba6841934310(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_30e8ba6841934310"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_30e8ba6841934310(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_30E8BA6841934310,
        GROUP_NAME,
        "count_rust_p_cat_error_warning_30e8ba6841934310"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_30e8ba6841934310)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_30e8ba6841934310)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_30e8ba6841934310)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_30e8ba6841934310)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_30e8ba6841934310)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_30e8ba6841934310)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_30e8ba6841934310)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_30e8ba6841934310)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_30e8ba6841934310)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_30e8ba6841934310)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_30e8ba6841934310)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_30e8ba6841934310)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_30e8ba6841934310)]
    fn reference_30e8ba6841934310(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_30e8ba6841934310"
        );
        std::hint::black_box(result)
    }
    fn setup_native_969a4cd024bbf16a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_969A4CD024BBF16A,
        GROUP_NAME,
        "count_rust_icon_apple_icon_opengraph_969a4cd024bbf16a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_969a4cd024bbf16a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_969a4cd024bbf16a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_969a4cd024bbf16a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_969a4cd024bbf16a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_969a4cd024bbf16a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_969a4cd024bbf16a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_969a4cd024bbf16a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_969a4cd024bbf16a)]
    #[bench::space_run(args = (8usize), setup = setup_native_969a4cd024bbf16a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_969a4cd024bbf16a)]
    #[bench::alternating(args = (10usize), setup = setup_native_969a4cd024bbf16a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_969a4cd024bbf16a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_969a4cd024bbf16a)]
    fn native_969a4cd024bbf16a(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_969a4cd024bbf16a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_969a4cd024bbf16a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_969A4CD024BBF16A,
        GROUP_NAME,
        "count_rust_icon_apple_icon_opengraph_969a4cd024bbf16a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_969a4cd024bbf16a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_969a4cd024bbf16a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_969a4cd024bbf16a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_969a4cd024bbf16a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_969a4cd024bbf16a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_969a4cd024bbf16a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_969a4cd024bbf16a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_969a4cd024bbf16a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_969a4cd024bbf16a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_969a4cd024bbf16a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_969a4cd024bbf16a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_969a4cd024bbf16a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_969a4cd024bbf16a)]
    fn reference_969a4cd024bbf16a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_969a4cd024bbf16a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bbf8b53b3e0dc7f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BBF8B53B3E0DC7F8,
        GROUP_NAME,
        "count_rust_iphone_watch_appletv_osmeta_bbf8b53b3e0dc7f8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bbf8b53b3e0dc7f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bbf8b53b3e0dc7f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bbf8b53b3e0dc7f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bbf8b53b3e0dc7f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bbf8b53b3e0dc7f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bbf8b53b3e0dc7f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bbf8b53b3e0dc7f8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bbf8b53b3e0dc7f8)]
    #[bench::space_run(args = (8usize), setup = setup_native_bbf8b53b3e0dc7f8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bbf8b53b3e0dc7f8)]
    #[bench::alternating(args = (10usize), setup = setup_native_bbf8b53b3e0dc7f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bbf8b53b3e0dc7f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bbf8b53b3e0dc7f8)]
    fn native_bbf8b53b3e0dc7f8(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bbf8b53b3e0dc7f8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bbf8b53b3e0dc7f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BBF8B53B3E0DC7F8,
        GROUP_NAME,
        "count_rust_iphone_watch_appletv_osmeta_bbf8b53b3e0dc7f8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bbf8b53b3e0dc7f8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bbf8b53b3e0dc7f8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bbf8b53b3e0dc7f8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bbf8b53b3e0dc7f8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bbf8b53b3e0dc7f8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bbf8b53b3e0dc7f8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bbf8b53b3e0dc7f8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bbf8b53b3e0dc7f8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bbf8b53b3e0dc7f8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bbf8b53b3e0dc7f8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bbf8b53b3e0dc7f8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bbf8b53b3e0dc7f8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bbf8b53b3e0dc7f8)]
    fn reference_bbf8b53b3e0dc7f8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bbf8b53b3e0dc7f8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_eeaddaf066646cab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EEADDAF066646CAB,
        GROUP_NAME,
        "count_rust_macosx_iphone_watch_appletv_eeaddaf066646cab"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_eeaddaf066646cab)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_eeaddaf066646cab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_eeaddaf066646cab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_eeaddaf066646cab)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_eeaddaf066646cab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_eeaddaf066646cab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_eeaddaf066646cab)]
    #[bench::zero_run(args = (7usize), setup = setup_native_eeaddaf066646cab)]
    #[bench::space_run(args = (8usize), setup = setup_native_eeaddaf066646cab)]
    #[bench::newline_run(args = (9usize), setup = setup_native_eeaddaf066646cab)]
    #[bench::alternating(args = (10usize), setup = setup_native_eeaddaf066646cab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_eeaddaf066646cab)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_eeaddaf066646cab)]
    fn native_eeaddaf066646cab(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_eeaddaf066646cab"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eeaddaf066646cab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EEADDAF066646CAB,
        GROUP_NAME,
        "count_rust_macosx_iphone_watch_appletv_eeaddaf066646cab"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eeaddaf066646cab)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eeaddaf066646cab)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eeaddaf066646cab)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eeaddaf066646cab)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eeaddaf066646cab)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eeaddaf066646cab)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eeaddaf066646cab)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eeaddaf066646cab)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eeaddaf066646cab)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eeaddaf066646cab)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eeaddaf066646cab)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eeaddaf066646cab)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eeaddaf066646cab)]
    fn reference_eeaddaf066646cab(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eeaddaf066646cab"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4f77a6f569e7cb0c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4F77A6F569E7CB0C,
        GROUP_NAME,
        "count_rust_s_class_def_async_4f77a6f569e7cb0c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4f77a6f569e7cb0c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4f77a6f569e7cb0c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4f77a6f569e7cb0c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4f77a6f569e7cb0c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4f77a6f569e7cb0c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4f77a6f569e7cb0c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4f77a6f569e7cb0c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4f77a6f569e7cb0c)]
    #[bench::space_run(args = (8usize), setup = setup_native_4f77a6f569e7cb0c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4f77a6f569e7cb0c)]
    #[bench::alternating(args = (10usize), setup = setup_native_4f77a6f569e7cb0c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4f77a6f569e7cb0c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4f77a6f569e7cb0c)]
    fn native_4f77a6f569e7cb0c(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4f77a6f569e7cb0c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4f77a6f569e7cb0c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4F77A6F569E7CB0C,
        GROUP_NAME,
        "count_rust_s_class_def_async_4f77a6f569e7cb0c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4f77a6f569e7cb0c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4f77a6f569e7cb0c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4f77a6f569e7cb0c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4f77a6f569e7cb0c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4f77a6f569e7cb0c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4f77a6f569e7cb0c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4f77a6f569e7cb0c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4f77a6f569e7cb0c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4f77a6f569e7cb0c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4f77a6f569e7cb0c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4f77a6f569e7cb0c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4f77a6f569e7cb0c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4f77a6f569e7cb0c)]
    fn reference_4f77a6f569e7cb0c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4f77a6f569e7cb0c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_59cfc1b694880464(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_59CFC1B694880464,
        GROUP_NAME,
        "count_rust_d_deg_grad_rad_59cfc1b694880464"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_59cfc1b694880464)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_59cfc1b694880464)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_59cfc1b694880464)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_59cfc1b694880464)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_59cfc1b694880464)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_59cfc1b694880464)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_59cfc1b694880464)]
    #[bench::zero_run(args = (7usize), setup = setup_native_59cfc1b694880464)]
    #[bench::space_run(args = (8usize), setup = setup_native_59cfc1b694880464)]
    #[bench::newline_run(args = (9usize), setup = setup_native_59cfc1b694880464)]
    #[bench::alternating(args = (10usize), setup = setup_native_59cfc1b694880464)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_59cfc1b694880464)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_59cfc1b694880464)]
    fn native_59cfc1b694880464(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_59cfc1b694880464"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_59cfc1b694880464(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_59CFC1B694880464,
        GROUP_NAME,
        "count_rust_d_deg_grad_rad_59cfc1b694880464"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_59cfc1b694880464)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_59cfc1b694880464)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_59cfc1b694880464)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_59cfc1b694880464)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_59cfc1b694880464)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_59cfc1b694880464)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_59cfc1b694880464)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_59cfc1b694880464)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_59cfc1b694880464)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_59cfc1b694880464)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_59cfc1b694880464)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_59cfc1b694880464)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_59cfc1b694880464)]
    fn reference_59cfc1b694880464(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_59cfc1b694880464"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b793bb3bbece9c85(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B793BB3BBECE9C85,
        GROUP_NAME,
        "count_rust_i_1_6_s_b793bb3bbece9c85"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b793bb3bbece9c85)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b793bb3bbece9c85)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b793bb3bbece9c85)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b793bb3bbece9c85)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b793bb3bbece9c85)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b793bb3bbece9c85)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b793bb3bbece9c85)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b793bb3bbece9c85)]
    #[bench::space_run(args = (8usize), setup = setup_native_b793bb3bbece9c85)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b793bb3bbece9c85)]
    #[bench::alternating(args = (10usize), setup = setup_native_b793bb3bbece9c85)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b793bb3bbece9c85)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b793bb3bbece9c85)]
    fn native_b793bb3bbece9c85(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b793bb3bbece9c85"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b793bb3bbece9c85(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B793BB3BBECE9C85,
        GROUP_NAME,
        "count_rust_i_1_6_s_b793bb3bbece9c85"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b793bb3bbece9c85)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b793bb3bbece9c85)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b793bb3bbece9c85)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b793bb3bbece9c85)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b793bb3bbece9c85)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b793bb3bbece9c85)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b793bb3bbece9c85)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b793bb3bbece9c85)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b793bb3bbece9c85)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b793bb3bbece9c85)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b793bb3bbece9c85)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b793bb3bbece9c85)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b793bb3bbece9c85)]
    fn reference_b793bb3bbece9c85(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b793bb3bbece9c85"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6e858c91830d2820(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6E858C91830D2820,
        GROUP_NAME,
        "count_rust_space_space_r_n_6e858c91830d2820"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6e858c91830d2820)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6e858c91830d2820)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6e858c91830d2820)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6e858c91830d2820)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6e858c91830d2820)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6e858c91830d2820)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6e858c91830d2820)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6e858c91830d2820)]
    #[bench::space_run(args = (8usize), setup = setup_native_6e858c91830d2820)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6e858c91830d2820)]
    #[bench::alternating(args = (10usize), setup = setup_native_6e858c91830d2820)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6e858c91830d2820)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6e858c91830d2820)]
    fn native_6e858c91830d2820(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6e858c91830d2820"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6e858c91830d2820(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6E858C91830D2820,
        GROUP_NAME,
        "count_rust_space_space_r_n_6e858c91830d2820"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6e858c91830d2820)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6e858c91830d2820)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6e858c91830d2820)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6e858c91830d2820)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6e858c91830d2820)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6e858c91830d2820)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6e858c91830d2820)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6e858c91830d2820)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6e858c91830d2820)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6e858c91830d2820)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6e858c91830d2820)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6e858c91830d2820)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6e858c91830d2820)]
    fn reference_6e858c91830d2820(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6e858c91830d2820"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9df161b8b0dc6a56(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9DF161B8B0DC6A56,
        GROUP_NAME,
        "count_rust_space_space_r_n_9df161b8b0dc6a56"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9df161b8b0dc6a56)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9df161b8b0dc6a56)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9df161b8b0dc6a56)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9df161b8b0dc6a56)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9df161b8b0dc6a56)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9df161b8b0dc6a56)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9df161b8b0dc6a56)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9df161b8b0dc6a56)]
    #[bench::space_run(args = (8usize), setup = setup_native_9df161b8b0dc6a56)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9df161b8b0dc6a56)]
    #[bench::alternating(args = (10usize), setup = setup_native_9df161b8b0dc6a56)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9df161b8b0dc6a56)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9df161b8b0dc6a56)]
    fn native_9df161b8b0dc6a56(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9df161b8b0dc6a56"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9df161b8b0dc6a56(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9DF161B8B0DC6A56,
        GROUP_NAME,
        "count_rust_space_space_r_n_9df161b8b0dc6a56"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9df161b8b0dc6a56)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9df161b8b0dc6a56)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9df161b8b0dc6a56)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9df161b8b0dc6a56)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9df161b8b0dc6a56)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9df161b8b0dc6a56)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9df161b8b0dc6a56)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9df161b8b0dc6a56)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9df161b8b0dc6a56)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9df161b8b0dc6a56)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9df161b8b0dc6a56)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9df161b8b0dc6a56)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9df161b8b0dc6a56)]
    fn reference_9df161b8b0dc6a56(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9df161b8b0dc6a56"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5f51f410f84ed110(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5F51F410F84ED110,
        GROUP_NAME,
        "count_rust_s_s_pure_s_5f51f410f84ed110"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5f51f410f84ed110)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5f51f410f84ed110)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5f51f410f84ed110)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5f51f410f84ed110)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5f51f410f84ed110)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5f51f410f84ed110)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5f51f410f84ed110)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5f51f410f84ed110)]
    #[bench::space_run(args = (8usize), setup = setup_native_5f51f410f84ed110)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5f51f410f84ed110)]
    #[bench::alternating(args = (10usize), setup = setup_native_5f51f410f84ed110)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5f51f410f84ed110)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5f51f410f84ed110)]
    fn native_5f51f410f84ed110(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5f51f410f84ed110"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5f51f410f84ed110(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5F51F410F84ED110,
        GROUP_NAME,
        "count_rust_s_s_pure_s_5f51f410f84ed110"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5f51f410f84ed110)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5f51f410f84ed110)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5f51f410f84ed110)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5f51f410f84ed110)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5f51f410f84ed110)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5f51f410f84ed110)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5f51f410f84ed110)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5f51f410f84ed110)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5f51f410f84ed110)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5f51f410f84ed110)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5f51f410f84ed110)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5f51f410f84ed110)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5f51f410f84ed110)]
    fn reference_5f51f410f84ed110(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5f51f410f84ed110"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fe16486698903e3b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FE16486698903E3B,
        GROUP_NAME,
        "count_rust_s_w_s_w_fe16486698903e3b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fe16486698903e3b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fe16486698903e3b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fe16486698903e3b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fe16486698903e3b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fe16486698903e3b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fe16486698903e3b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fe16486698903e3b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fe16486698903e3b)]
    #[bench::space_run(args = (8usize), setup = setup_native_fe16486698903e3b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fe16486698903e3b)]
    #[bench::alternating(args = (10usize), setup = setup_native_fe16486698903e3b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fe16486698903e3b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fe16486698903e3b)]
    fn native_fe16486698903e3b(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fe16486698903e3b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fe16486698903e3b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FE16486698903E3B,
        GROUP_NAME,
        "count_rust_s_w_s_w_fe16486698903e3b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fe16486698903e3b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fe16486698903e3b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fe16486698903e3b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fe16486698903e3b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fe16486698903e3b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fe16486698903e3b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fe16486698903e3b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fe16486698903e3b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fe16486698903e3b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fe16486698903e3b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fe16486698903e3b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fe16486698903e3b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fe16486698903e3b)]
    fn reference_fe16486698903e3b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fe16486698903e3b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_988081b62495ae3d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_988081B62495AE3D,
        GROUP_NAME,
        "count_rust_s_d_d_s_988081b62495ae3d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_988081b62495ae3d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_988081b62495ae3d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_988081b62495ae3d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_988081b62495ae3d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_988081b62495ae3d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_988081b62495ae3d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_988081b62495ae3d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_988081b62495ae3d)]
    #[bench::space_run(args = (8usize), setup = setup_native_988081b62495ae3d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_988081b62495ae3d)]
    #[bench::alternating(args = (10usize), setup = setup_native_988081b62495ae3d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_988081b62495ae3d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_988081b62495ae3d)]
    fn native_988081b62495ae3d(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_988081b62495ae3d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_988081b62495ae3d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_988081B62495AE3D,
        GROUP_NAME,
        "count_rust_s_d_d_s_988081b62495ae3d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_988081b62495ae3d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_988081b62495ae3d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_988081b62495ae3d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_988081b62495ae3d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_988081b62495ae3d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_988081b62495ae3d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_988081b62495ae3d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_988081b62495ae3d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_988081b62495ae3d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_988081b62495ae3d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_988081b62495ae3d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_988081b62495ae3d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_988081b62495ae3d)]
    fn reference_988081b62495ae3d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_988081b62495ae3d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5f0945b804a6dbd3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5F0945B804A6DBD3,
        GROUP_NAME,
        "count_rust_i_s_doctype_html_5f0945b804a6dbd3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5f0945b804a6dbd3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5f0945b804a6dbd3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5f0945b804a6dbd3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5f0945b804a6dbd3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5f0945b804a6dbd3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5f0945b804a6dbd3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5f0945b804a6dbd3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5f0945b804a6dbd3)]
    #[bench::space_run(args = (8usize), setup = setup_native_5f0945b804a6dbd3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5f0945b804a6dbd3)]
    #[bench::alternating(args = (10usize), setup = setup_native_5f0945b804a6dbd3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5f0945b804a6dbd3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5f0945b804a6dbd3)]
    fn native_5f0945b804a6dbd3(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5f0945b804a6dbd3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5f0945b804a6dbd3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5F0945B804A6DBD3,
        GROUP_NAME,
        "count_rust_i_s_doctype_html_5f0945b804a6dbd3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5f0945b804a6dbd3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5f0945b804a6dbd3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5f0945b804a6dbd3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5f0945b804a6dbd3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5f0945b804a6dbd3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5f0945b804a6dbd3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5f0945b804a6dbd3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5f0945b804a6dbd3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5f0945b804a6dbd3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5f0945b804a6dbd3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5f0945b804a6dbd3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5f0945b804a6dbd3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5f0945b804a6dbd3)]
    fn reference_5f0945b804a6dbd3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5f0945b804a6dbd3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_59d92ec4b2eaed2f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_59D92EC4B2EAED2F,
        GROUP_NAME,
        "count_rust_s_a_za_z_59d92ec4b2eaed2f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_59d92ec4b2eaed2f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_59d92ec4b2eaed2f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_59d92ec4b2eaed2f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_59d92ec4b2eaed2f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_59d92ec4b2eaed2f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_59d92ec4b2eaed2f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_59d92ec4b2eaed2f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_59d92ec4b2eaed2f)]
    #[bench::space_run(args = (8usize), setup = setup_native_59d92ec4b2eaed2f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_59d92ec4b2eaed2f)]
    #[bench::alternating(args = (10usize), setup = setup_native_59d92ec4b2eaed2f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_59d92ec4b2eaed2f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_59d92ec4b2eaed2f)]
    fn native_59d92ec4b2eaed2f(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_59d92ec4b2eaed2f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_59d92ec4b2eaed2f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_59D92EC4B2EAED2F,
        GROUP_NAME,
        "count_rust_s_a_za_z_59d92ec4b2eaed2f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_59d92ec4b2eaed2f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_59d92ec4b2eaed2f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_59d92ec4b2eaed2f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_59d92ec4b2eaed2f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_59d92ec4b2eaed2f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_59d92ec4b2eaed2f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_59d92ec4b2eaed2f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_59d92ec4b2eaed2f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_59d92ec4b2eaed2f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_59d92ec4b2eaed2f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_59d92ec4b2eaed2f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_59d92ec4b2eaed2f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_59d92ec4b2eaed2f)]
    fn reference_59d92ec4b2eaed2f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_59d92ec4b2eaed2f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_33b30395828d319b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_33B30395828D319B,
        GROUP_NAME,
        "count_rust_s_0_9_2_33b30395828d319b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_33b30395828d319b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_33b30395828d319b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_33b30395828d319b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_33b30395828d319b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_33b30395828d319b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_33b30395828d319b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_33b30395828d319b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_33b30395828d319b)]
    #[bench::space_run(args = (8usize), setup = setup_native_33b30395828d319b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_33b30395828d319b)]
    #[bench::alternating(args = (10usize), setup = setup_native_33b30395828d319b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_33b30395828d319b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_33b30395828d319b)]
    fn native_33b30395828d319b(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_33b30395828d319b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_33b30395828d319b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_33B30395828D319B,
        GROUP_NAME,
        "count_rust_s_0_9_2_33b30395828d319b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_33b30395828d319b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_33b30395828d319b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_33b30395828d319b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_33b30395828d319b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_33b30395828d319b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_33b30395828d319b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_33b30395828d319b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_33b30395828d319b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_33b30395828d319b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_33b30395828d319b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_33b30395828d319b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_33b30395828d319b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_33b30395828d319b)]
    fn reference_33b30395828d319b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_33b30395828d319b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b1103ecc4b85327f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B1103ECC4B85327F,
        GROUP_NAME,
        "count_rust_s_let_const_var_b1103ecc4b85327f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b1103ecc4b85327f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b1103ecc4b85327f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b1103ecc4b85327f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b1103ecc4b85327f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b1103ecc4b85327f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b1103ecc4b85327f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b1103ecc4b85327f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b1103ecc4b85327f)]
    #[bench::space_run(args = (8usize), setup = setup_native_b1103ecc4b85327f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b1103ecc4b85327f)]
    #[bench::alternating(args = (10usize), setup = setup_native_b1103ecc4b85327f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b1103ecc4b85327f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b1103ecc4b85327f)]
    fn native_b1103ecc4b85327f(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b1103ecc4b85327f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b1103ecc4b85327f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B1103ECC4B85327F,
        GROUP_NAME,
        "count_rust_s_let_const_var_b1103ecc4b85327f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b1103ecc4b85327f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b1103ecc4b85327f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b1103ecc4b85327f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b1103ecc4b85327f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b1103ecc4b85327f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b1103ecc4b85327f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b1103ecc4b85327f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b1103ecc4b85327f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b1103ecc4b85327f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b1103ecc4b85327f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b1103ecc4b85327f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b1103ecc4b85327f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b1103ecc4b85327f)]
    fn reference_b1103ecc4b85327f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b1103ecc4b85327f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6215bf6b0c891fab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6215BF6B0C891FAB,
        GROUP_NAME,
        "count_rust_i_jpg_png_6215bf6b0c891fab"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6215bf6b0c891fab)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6215bf6b0c891fab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6215bf6b0c891fab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6215bf6b0c891fab)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6215bf6b0c891fab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6215bf6b0c891fab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6215bf6b0c891fab)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6215bf6b0c891fab)]
    #[bench::space_run(args = (8usize), setup = setup_native_6215bf6b0c891fab)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6215bf6b0c891fab)]
    #[bench::alternating(args = (10usize), setup = setup_native_6215bf6b0c891fab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6215bf6b0c891fab)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6215bf6b0c891fab)]
    fn native_6215bf6b0c891fab(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6215bf6b0c891fab"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6215bf6b0c891fab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6215BF6B0C891FAB,
        GROUP_NAME,
        "count_rust_i_jpg_png_6215bf6b0c891fab"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6215bf6b0c891fab)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6215bf6b0c891fab)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6215bf6b0c891fab)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6215bf6b0c891fab)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6215bf6b0c891fab)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6215bf6b0c891fab)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6215bf6b0c891fab)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6215bf6b0c891fab)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6215bf6b0c891fab)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6215bf6b0c891fab)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6215bf6b0c891fab)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6215bf6b0c891fab)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6215bf6b0c891fab)]
    fn reference_6215bf6b0c891fab(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6215bf6b0c891fab"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8a754c9037b84727(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8A754C9037B84727,
        GROUP_NAME,
        "count_rust_i_jpg_jpeg_png_8a754c9037b84727"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8a754c9037b84727)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8a754c9037b84727)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8a754c9037b84727)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8a754c9037b84727)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8a754c9037b84727)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8a754c9037b84727)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8a754c9037b84727)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8a754c9037b84727)]
    #[bench::space_run(args = (8usize), setup = setup_native_8a754c9037b84727)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8a754c9037b84727)]
    #[bench::alternating(args = (10usize), setup = setup_native_8a754c9037b84727)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8a754c9037b84727)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8a754c9037b84727)]
    fn native_8a754c9037b84727(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8a754c9037b84727"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8a754c9037b84727(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8A754C9037B84727,
        GROUP_NAME,
        "count_rust_i_jpg_jpeg_png_8a754c9037b84727"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8a754c9037b84727)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8a754c9037b84727)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8a754c9037b84727)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8a754c9037b84727)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8a754c9037b84727)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8a754c9037b84727)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8a754c9037b84727)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8a754c9037b84727)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8a754c9037b84727)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8a754c9037b84727)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8a754c9037b84727)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8a754c9037b84727)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8a754c9037b84727)]
    fn reference_8a754c9037b84727(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8a754c9037b84727"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9475396b6d702723(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9475396B6D702723,
        GROUP_NAME,
        "count_rust_s_s_returns_throws_9475396b6d702723"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9475396b6d702723)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9475396b6d702723)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9475396b6d702723)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9475396b6d702723)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9475396b6d702723)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9475396b6d702723)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9475396b6d702723)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9475396b6d702723)]
    #[bench::space_run(args = (8usize), setup = setup_native_9475396b6d702723)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9475396b6d702723)]
    #[bench::alternating(args = (10usize), setup = setup_native_9475396b6d702723)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9475396b6d702723)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9475396b6d702723)]
    fn native_9475396b6d702723(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9475396b6d702723"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9475396b6d702723(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9475396B6D702723,
        GROUP_NAME,
        "count_rust_s_s_returns_throws_9475396b6d702723"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9475396b6d702723)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9475396b6d702723)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9475396b6d702723)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9475396b6d702723)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9475396b6d702723)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9475396b6d702723)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9475396b6d702723)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9475396b6d702723)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9475396b6d702723)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9475396b6d702723)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9475396b6d702723)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9475396b6d702723)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9475396b6d702723)]
    fn reference_9475396b6d702723(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9475396b6d702723"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3167a58b36627372(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3167A58B36627372,
        GROUP_NAME,
        "count_rust_s_constructor_class_ignore_3167a58b36627372"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3167a58b36627372)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3167a58b36627372)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3167a58b36627372)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3167a58b36627372)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3167a58b36627372)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3167a58b36627372)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3167a58b36627372)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3167a58b36627372)]
    #[bench::space_run(args = (8usize), setup = setup_native_3167a58b36627372)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3167a58b36627372)]
    #[bench::alternating(args = (10usize), setup = setup_native_3167a58b36627372)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3167a58b36627372)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3167a58b36627372)]
    fn native_3167a58b36627372(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3167a58b36627372"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3167a58b36627372(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3167A58B36627372,
        GROUP_NAME,
        "count_rust_s_constructor_class_ignore_3167a58b36627372"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3167a58b36627372)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3167a58b36627372)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3167a58b36627372)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3167a58b36627372)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3167a58b36627372)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3167a58b36627372)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3167a58b36627372)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3167a58b36627372)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3167a58b36627372)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3167a58b36627372)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3167a58b36627372)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3167a58b36627372)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3167a58b36627372)]
    fn reference_3167a58b36627372(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3167a58b36627372"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1b158d1c9f34cec9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1B158D1C9F34CEC9,
        GROUP_NAME,
        "count_rust_s_s_category_group_1b158d1c9f34cec9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1b158d1c9f34cec9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1b158d1c9f34cec9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1b158d1c9f34cec9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1b158d1c9f34cec9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1b158d1c9f34cec9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1b158d1c9f34cec9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1b158d1c9f34cec9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1b158d1c9f34cec9)]
    #[bench::space_run(args = (8usize), setup = setup_native_1b158d1c9f34cec9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1b158d1c9f34cec9)]
    #[bench::alternating(args = (10usize), setup = setup_native_1b158d1c9f34cec9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1b158d1c9f34cec9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1b158d1c9f34cec9)]
    fn native_1b158d1c9f34cec9(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1b158d1c9f34cec9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1b158d1c9f34cec9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1B158D1C9F34CEC9,
        GROUP_NAME,
        "count_rust_s_s_category_group_1b158d1c9f34cec9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1b158d1c9f34cec9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1b158d1c9f34cec9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1b158d1c9f34cec9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1b158d1c9f34cec9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1b158d1c9f34cec9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1b158d1c9f34cec9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1b158d1c9f34cec9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1b158d1c9f34cec9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1b158d1c9f34cec9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1b158d1c9f34cec9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1b158d1c9f34cec9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1b158d1c9f34cec9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1b158d1c9f34cec9)]
    fn reference_1b158d1c9f34cec9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1b158d1c9f34cec9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1e0c2fd00b128635(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1E0C2FD00B128635,
        GROUP_NAME,
        "count_rust_s_html_head_body_1e0c2fd00b128635"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1e0c2fd00b128635)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1e0c2fd00b128635)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1e0c2fd00b128635)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1e0c2fd00b128635)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1e0c2fd00b128635)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1e0c2fd00b128635)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1e0c2fd00b128635)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1e0c2fd00b128635)]
    #[bench::space_run(args = (8usize), setup = setup_native_1e0c2fd00b128635)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1e0c2fd00b128635)]
    #[bench::alternating(args = (10usize), setup = setup_native_1e0c2fd00b128635)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1e0c2fd00b128635)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1e0c2fd00b128635)]
    fn native_1e0c2fd00b128635(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1e0c2fd00b128635"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1e0c2fd00b128635(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1E0C2FD00B128635,
        GROUP_NAME,
        "count_rust_s_html_head_body_1e0c2fd00b128635"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1e0c2fd00b128635)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1e0c2fd00b128635)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1e0c2fd00b128635)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1e0c2fd00b128635)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1e0c2fd00b128635)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1e0c2fd00b128635)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1e0c2fd00b128635)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1e0c2fd00b128635)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1e0c2fd00b128635)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1e0c2fd00b128635)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1e0c2fd00b128635)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1e0c2fd00b128635)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1e0c2fd00b128635)]
    fn reference_1e0c2fd00b128635(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1e0c2fd00b128635"
        );
        std::hint::black_box(result)
    }
    fn setup_native_39c78610e415ebcc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_39C78610E415EBCC,
        GROUP_NAME,
        "count_rust_0_9_0_9_39c78610e415ebcc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_39c78610e415ebcc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_39c78610e415ebcc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_39c78610e415ebcc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_39c78610e415ebcc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_39c78610e415ebcc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_39c78610e415ebcc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_39c78610e415ebcc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_39c78610e415ebcc)]
    #[bench::space_run(args = (8usize), setup = setup_native_39c78610e415ebcc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_39c78610e415ebcc)]
    #[bench::alternating(args = (10usize), setup = setup_native_39c78610e415ebcc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_39c78610e415ebcc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_39c78610e415ebcc)]
    fn native_39c78610e415ebcc(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_39c78610e415ebcc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_39c78610e415ebcc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_39C78610E415EBCC,
        GROUP_NAME,
        "count_rust_0_9_0_9_39c78610e415ebcc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_39c78610e415ebcc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_39c78610e415ebcc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_39c78610e415ebcc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_39c78610e415ebcc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_39c78610e415ebcc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_39c78610e415ebcc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_39c78610e415ebcc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_39c78610e415ebcc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_39c78610e415ebcc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_39c78610e415ebcc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_39c78610e415ebcc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_39c78610e415ebcc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_39c78610e415ebcc)]
    fn reference_39c78610e415ebcc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_39c78610e415ebcc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5d729d0972f02402(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5D729D0972F02402,
        GROUP_NAME,
        "count_rust_x_https_git_support_5d729d0972f02402"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5d729d0972f02402)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5d729d0972f02402)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5d729d0972f02402)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5d729d0972f02402)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5d729d0972f02402)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5d729d0972f02402)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5d729d0972f02402)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5d729d0972f02402)]
    #[bench::space_run(args = (8usize), setup = setup_native_5d729d0972f02402)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5d729d0972f02402)]
    #[bench::alternating(args = (10usize), setup = setup_native_5d729d0972f02402)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5d729d0972f02402)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5d729d0972f02402)]
    fn native_5d729d0972f02402(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5d729d0972f02402"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5d729d0972f02402(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5D729D0972F02402,
        GROUP_NAME,
        "count_rust_x_https_git_support_5d729d0972f02402"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5d729d0972f02402)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5d729d0972f02402)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5d729d0972f02402)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5d729d0972f02402)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5d729d0972f02402)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5d729d0972f02402)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5d729d0972f02402)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5d729d0972f02402)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5d729d0972f02402)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5d729d0972f02402)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5d729d0972f02402)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5d729d0972f02402)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5d729d0972f02402)]
    fn reference_5d729d0972f02402(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5d729d0972f02402"
        );
        std::hint::black_box(result)
    }
    fn setup_native_858c1992ff7a9e5d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_858C1992FF7A9E5D,
        GROUP_NAME,
        "count_rust_x_https_git_support_858c1992ff7a9e5d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_858c1992ff7a9e5d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_858c1992ff7a9e5d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_858c1992ff7a9e5d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_858c1992ff7a9e5d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_858c1992ff7a9e5d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_858c1992ff7a9e5d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_858c1992ff7a9e5d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_858c1992ff7a9e5d)]
    #[bench::space_run(args = (8usize), setup = setup_native_858c1992ff7a9e5d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_858c1992ff7a9e5d)]
    #[bench::alternating(args = (10usize), setup = setup_native_858c1992ff7a9e5d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_858c1992ff7a9e5d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_858c1992ff7a9e5d)]
    fn native_858c1992ff7a9e5d(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_858c1992ff7a9e5d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_858c1992ff7a9e5d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_858C1992FF7A9E5D,
        GROUP_NAME,
        "count_rust_x_https_git_support_858c1992ff7a9e5d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_858c1992ff7a9e5d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_858c1992ff7a9e5d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_858c1992ff7a9e5d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_858c1992ff7a9e5d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_858c1992ff7a9e5d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_858c1992ff7a9e5d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_858c1992ff7a9e5d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_858c1992ff7a9e5d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_858c1992ff7a9e5d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_858c1992ff7a9e5d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_858c1992ff7a9e5d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_858c1992ff7a9e5d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_858c1992ff7a9e5d)]
    fn reference_858c1992ff7a9e5d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_858c1992ff7a9e5d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f54b1bb3b65aed52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F54B1BB3B65AED52,
        GROUP_NAME,
        "count_rust_process_d_still_waiting_f54b1bb3b65aed52"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f54b1bb3b65aed52)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f54b1bb3b65aed52)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f54b1bb3b65aed52)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f54b1bb3b65aed52)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f54b1bb3b65aed52)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f54b1bb3b65aed52)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f54b1bb3b65aed52)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f54b1bb3b65aed52)]
    #[bench::space_run(args = (8usize), setup = setup_native_f54b1bb3b65aed52)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f54b1bb3b65aed52)]
    #[bench::alternating(args = (10usize), setup = setup_native_f54b1bb3b65aed52)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f54b1bb3b65aed52)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f54b1bb3b65aed52)]
    fn native_f54b1bb3b65aed52(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f54b1bb3b65aed52"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f54b1bb3b65aed52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F54B1BB3B65AED52,
        GROUP_NAME,
        "count_rust_process_d_still_waiting_f54b1bb3b65aed52"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f54b1bb3b65aed52)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f54b1bb3b65aed52)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f54b1bb3b65aed52)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f54b1bb3b65aed52)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f54b1bb3b65aed52)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f54b1bb3b65aed52)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f54b1bb3b65aed52)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f54b1bb3b65aed52)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f54b1bb3b65aed52)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f54b1bb3b65aed52)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f54b1bb3b65aed52)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f54b1bb3b65aed52)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f54b1bb3b65aed52)]
    fn reference_f54b1bb3b65aed52(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f54b1bb3b65aed52"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d0f0f46de8db9cfc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D0F0F46DE8DB9CFC,
        GROUP_NAME,
        "count_rust_s_s_s_d0f0f46de8db9cfc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d0f0f46de8db9cfc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d0f0f46de8db9cfc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d0f0f46de8db9cfc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d0f0f46de8db9cfc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d0f0f46de8db9cfc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d0f0f46de8db9cfc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d0f0f46de8db9cfc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d0f0f46de8db9cfc)]
    #[bench::space_run(args = (8usize), setup = setup_native_d0f0f46de8db9cfc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d0f0f46de8db9cfc)]
    #[bench::alternating(args = (10usize), setup = setup_native_d0f0f46de8db9cfc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d0f0f46de8db9cfc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d0f0f46de8db9cfc)]
    fn native_d0f0f46de8db9cfc(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d0f0f46de8db9cfc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d0f0f46de8db9cfc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D0F0F46DE8DB9CFC,
        GROUP_NAME,
        "count_rust_s_s_s_d0f0f46de8db9cfc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d0f0f46de8db9cfc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d0f0f46de8db9cfc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d0f0f46de8db9cfc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d0f0f46de8db9cfc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d0f0f46de8db9cfc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d0f0f46de8db9cfc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d0f0f46de8db9cfc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d0f0f46de8db9cfc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d0f0f46de8db9cfc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d0f0f46de8db9cfc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d0f0f46de8db9cfc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d0f0f46de8db9cfc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d0f0f46de8db9cfc)]
    fn reference_d0f0f46de8db9cfc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d0f0f46de8db9cfc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c099e7bb51a9e04c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C099E7BB51A9E04C,
        GROUP_NAME,
        "count_rust_b_dev_null_c099e7bb51a9e04c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c099e7bb51a9e04c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c099e7bb51a9e04c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c099e7bb51a9e04c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c099e7bb51a9e04c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c099e7bb51a9e04c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c099e7bb51a9e04c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c099e7bb51a9e04c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c099e7bb51a9e04c)]
    #[bench::space_run(args = (8usize), setup = setup_native_c099e7bb51a9e04c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c099e7bb51a9e04c)]
    #[bench::alternating(args = (10usize), setup = setup_native_c099e7bb51a9e04c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c099e7bb51a9e04c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c099e7bb51a9e04c)]
    fn native_c099e7bb51a9e04c(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c099e7bb51a9e04c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c099e7bb51a9e04c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C099E7BB51A9E04C,
        GROUP_NAME,
        "count_rust_b_dev_null_c099e7bb51a9e04c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c099e7bb51a9e04c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c099e7bb51a9e04c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c099e7bb51a9e04c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c099e7bb51a9e04c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c099e7bb51a9e04c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c099e7bb51a9e04c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c099e7bb51a9e04c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c099e7bb51a9e04c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c099e7bb51a9e04c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c099e7bb51a9e04c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c099e7bb51a9e04c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c099e7bb51a9e04c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c099e7bb51a9e04c)]
    fn reference_c099e7bb51a9e04c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c099e7bb51a9e04c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d8363c12a7e5d149(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D8363C12A7E5D149,
        GROUP_NAME,
        "count_rust_a_dev_null_d8363c12a7e5d149"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d8363c12a7e5d149)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d8363c12a7e5d149)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d8363c12a7e5d149)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d8363c12a7e5d149)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d8363c12a7e5d149)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d8363c12a7e5d149)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d8363c12a7e5d149)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d8363c12a7e5d149)]
    #[bench::space_run(args = (8usize), setup = setup_native_d8363c12a7e5d149)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d8363c12a7e5d149)]
    #[bench::alternating(args = (10usize), setup = setup_native_d8363c12a7e5d149)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d8363c12a7e5d149)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d8363c12a7e5d149)]
    fn native_d8363c12a7e5d149(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d8363c12a7e5d149"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d8363c12a7e5d149(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D8363C12A7E5D149,
        GROUP_NAME,
        "count_rust_a_dev_null_d8363c12a7e5d149"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d8363c12a7e5d149)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d8363c12a7e5d149)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d8363c12a7e5d149)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d8363c12a7e5d149)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d8363c12a7e5d149)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d8363c12a7e5d149)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d8363c12a7e5d149)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d8363c12a7e5d149)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d8363c12a7e5d149)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d8363c12a7e5d149)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d8363c12a7e5d149)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d8363c12a7e5d149)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d8363c12a7e5d149)]
    fn reference_d8363c12a7e5d149(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d8363c12a7e5d149"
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
                criterion::BenchmarkId::new(NATIVE_8E1C8BF4FFD234EB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8e1c8bf4ffd234eb(regime);
                    bencher.iter(|| native_8e1c8bf4ffd234eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8E1C8BF4FFD234EB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8e1c8bf4ffd234eb(regime);
                    bencher.iter(|| reference_8e1c8bf4ffd234eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2B2F4168213F3677.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2b2f4168213f3677(regime);
                    bencher.iter(|| native_2b2f4168213f3677(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2B2F4168213F3677.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2b2f4168213f3677(regime);
                    bencher.iter(|| reference_2b2f4168213f3677(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E0DA2D0AF4B62D6C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e0da2d0af4b62d6c(regime);
                    bencher.iter(|| native_e0da2d0af4b62d6c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E0DA2D0AF4B62D6C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e0da2d0af4b62d6c(regime);
                    bencher.iter(|| reference_e0da2d0af4b62d6c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_30E8BA6841934310.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_30e8ba6841934310(regime);
                    bencher.iter(|| native_30e8ba6841934310(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_30E8BA6841934310.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_30e8ba6841934310(regime);
                    bencher.iter(|| reference_30e8ba6841934310(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_969A4CD024BBF16A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_969a4cd024bbf16a(regime);
                    bencher.iter(|| native_969a4cd024bbf16a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_969A4CD024BBF16A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_969a4cd024bbf16a(regime);
                    bencher.iter(|| reference_969a4cd024bbf16a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BBF8B53B3E0DC7F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bbf8b53b3e0dc7f8(regime);
                    bencher.iter(|| native_bbf8b53b3e0dc7f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BBF8B53B3E0DC7F8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bbf8b53b3e0dc7f8(regime);
                    bencher.iter(|| reference_bbf8b53b3e0dc7f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EEADDAF066646CAB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_eeaddaf066646cab(regime);
                    bencher.iter(|| native_eeaddaf066646cab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EEADDAF066646CAB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eeaddaf066646cab(regime);
                    bencher.iter(|| reference_eeaddaf066646cab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4F77A6F569E7CB0C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4f77a6f569e7cb0c(regime);
                    bencher.iter(|| native_4f77a6f569e7cb0c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4F77A6F569E7CB0C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4f77a6f569e7cb0c(regime);
                    bencher.iter(|| reference_4f77a6f569e7cb0c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_59CFC1B694880464.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_59cfc1b694880464(regime);
                    bencher.iter(|| native_59cfc1b694880464(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_59CFC1B694880464.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_59cfc1b694880464(regime);
                    bencher.iter(|| reference_59cfc1b694880464(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B793BB3BBECE9C85.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b793bb3bbece9c85(regime);
                    bencher.iter(|| native_b793bb3bbece9c85(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B793BB3BBECE9C85.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b793bb3bbece9c85(regime);
                    bencher.iter(|| reference_b793bb3bbece9c85(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6E858C91830D2820.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6e858c91830d2820(regime);
                    bencher.iter(|| native_6e858c91830d2820(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6E858C91830D2820.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6e858c91830d2820(regime);
                    bencher.iter(|| reference_6e858c91830d2820(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9DF161B8B0DC6A56.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9df161b8b0dc6a56(regime);
                    bencher.iter(|| native_9df161b8b0dc6a56(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9DF161B8B0DC6A56.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9df161b8b0dc6a56(regime);
                    bencher.iter(|| reference_9df161b8b0dc6a56(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5F51F410F84ED110.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5f51f410f84ed110(regime);
                    bencher.iter(|| native_5f51f410f84ed110(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5F51F410F84ED110.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5f51f410f84ed110(regime);
                    bencher.iter(|| reference_5f51f410f84ed110(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FE16486698903E3B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fe16486698903e3b(regime);
                    bencher.iter(|| native_fe16486698903e3b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FE16486698903E3B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fe16486698903e3b(regime);
                    bencher.iter(|| reference_fe16486698903e3b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_988081B62495AE3D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_988081b62495ae3d(regime);
                    bencher.iter(|| native_988081b62495ae3d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_988081B62495AE3D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_988081b62495ae3d(regime);
                    bencher.iter(|| reference_988081b62495ae3d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5F0945B804A6DBD3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5f0945b804a6dbd3(regime);
                    bencher.iter(|| native_5f0945b804a6dbd3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5F0945B804A6DBD3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5f0945b804a6dbd3(regime);
                    bencher.iter(|| reference_5f0945b804a6dbd3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_59D92EC4B2EAED2F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_59d92ec4b2eaed2f(regime);
                    bencher.iter(|| native_59d92ec4b2eaed2f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_59D92EC4B2EAED2F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_59d92ec4b2eaed2f(regime);
                    bencher.iter(|| reference_59d92ec4b2eaed2f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_33B30395828D319B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_33b30395828d319b(regime);
                    bencher.iter(|| native_33b30395828d319b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_33B30395828D319B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_33b30395828d319b(regime);
                    bencher.iter(|| reference_33b30395828d319b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B1103ECC4B85327F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b1103ecc4b85327f(regime);
                    bencher.iter(|| native_b1103ecc4b85327f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B1103ECC4B85327F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b1103ecc4b85327f(regime);
                    bencher.iter(|| reference_b1103ecc4b85327f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6215BF6B0C891FAB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6215bf6b0c891fab(regime);
                    bencher.iter(|| native_6215bf6b0c891fab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6215BF6B0C891FAB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6215bf6b0c891fab(regime);
                    bencher.iter(|| reference_6215bf6b0c891fab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8A754C9037B84727.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8a754c9037b84727(regime);
                    bencher.iter(|| native_8a754c9037b84727(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8A754C9037B84727.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8a754c9037b84727(regime);
                    bencher.iter(|| reference_8a754c9037b84727(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9475396B6D702723.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9475396b6d702723(regime);
                    bencher.iter(|| native_9475396b6d702723(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9475396B6D702723.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9475396b6d702723(regime);
                    bencher.iter(|| reference_9475396b6d702723(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3167A58B36627372.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3167a58b36627372(regime);
                    bencher.iter(|| native_3167a58b36627372(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3167A58B36627372.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3167a58b36627372(regime);
                    bencher.iter(|| reference_3167a58b36627372(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1B158D1C9F34CEC9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1b158d1c9f34cec9(regime);
                    bencher.iter(|| native_1b158d1c9f34cec9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1B158D1C9F34CEC9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1b158d1c9f34cec9(regime);
                    bencher.iter(|| reference_1b158d1c9f34cec9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1E0C2FD00B128635.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1e0c2fd00b128635(regime);
                    bencher.iter(|| native_1e0c2fd00b128635(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1E0C2FD00B128635.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1e0c2fd00b128635(regime);
                    bencher.iter(|| reference_1e0c2fd00b128635(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_39C78610E415EBCC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_39c78610e415ebcc(regime);
                    bencher.iter(|| native_39c78610e415ebcc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_39C78610E415EBCC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_39c78610e415ebcc(regime);
                    bencher.iter(|| reference_39c78610e415ebcc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5D729D0972F02402.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5d729d0972f02402(regime);
                    bencher.iter(|| native_5d729d0972f02402(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5D729D0972F02402.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5d729d0972f02402(regime);
                    bencher.iter(|| reference_5d729d0972f02402(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_858C1992FF7A9E5D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_858c1992ff7a9e5d(regime);
                    bencher.iter(|| native_858c1992ff7a9e5d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_858C1992FF7A9E5D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_858c1992ff7a9e5d(regime);
                    bencher.iter(|| reference_858c1992ff7a9e5d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F54B1BB3B65AED52.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f54b1bb3b65aed52(regime);
                    bencher.iter(|| native_f54b1bb3b65aed52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F54B1BB3B65AED52.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f54b1bb3b65aed52(regime);
                    bencher.iter(|| reference_f54b1bb3b65aed52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D0F0F46DE8DB9CFC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d0f0f46de8db9cfc(regime);
                    bencher.iter(|| native_d0f0f46de8db9cfc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D0F0F46DE8DB9CFC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d0f0f46de8db9cfc(regime);
                    bencher.iter(|| reference_d0f0f46de8db9cfc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C099E7BB51A9E04C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c099e7bb51a9e04c(regime);
                    bencher.iter(|| native_c099e7bb51a9e04c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C099E7BB51A9E04C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c099e7bb51a9e04c(regime);
                    bencher.iter(|| reference_c099e7bb51a9e04c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D8363C12A7E5D149.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d8363c12a7e5d149(regime);
                    bencher.iter(|| native_d8363c12a7e5d149(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D8363C12A7E5D149.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d8363c12a7e5d149(regime);
                    bencher.iter(|| reference_d8363c12a7e5d149(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_8E1C8BF4FFD234EB , REFERENCE_8E1C8BF4FFD234EB , NATIVE_2B2F4168213F3677 , REFERENCE_2B2F4168213F3677 , NATIVE_E0DA2D0AF4B62D6C , REFERENCE_E0DA2D0AF4B62D6C , NATIVE_30E8BA6841934310 , REFERENCE_30E8BA6841934310 , NATIVE_969A4CD024BBF16A , REFERENCE_969A4CD024BBF16A , NATIVE_BBF8B53B3E0DC7F8 , REFERENCE_BBF8B53B3E0DC7F8 , NATIVE_EEADDAF066646CAB , REFERENCE_EEADDAF066646CAB , NATIVE_4F77A6F569E7CB0C , REFERENCE_4F77A6F569E7CB0C , NATIVE_59CFC1B694880464 , REFERENCE_59CFC1B694880464 , NATIVE_B793BB3BBECE9C85 , REFERENCE_B793BB3BBECE9C85 , NATIVE_6E858C91830D2820 , REFERENCE_6E858C91830D2820 , NATIVE_9DF161B8B0DC6A56 , REFERENCE_9DF161B8B0DC6A56 , NATIVE_5F51F410F84ED110 , REFERENCE_5F51F410F84ED110 , NATIVE_FE16486698903E3B , REFERENCE_FE16486698903E3B , NATIVE_988081B62495AE3D , REFERENCE_988081B62495AE3D , NATIVE_5F0945B804A6DBD3 , REFERENCE_5F0945B804A6DBD3 , NATIVE_59D92EC4B2EAED2F , REFERENCE_59D92EC4B2EAED2F , NATIVE_33B30395828D319B , REFERENCE_33B30395828D319B , NATIVE_B1103ECC4B85327F , REFERENCE_B1103ECC4B85327F , NATIVE_6215BF6B0C891FAB , REFERENCE_6215BF6B0C891FAB , NATIVE_8A754C9037B84727 , REFERENCE_8A754C9037B84727 , NATIVE_9475396B6D702723 , REFERENCE_9475396B6D702723 , NATIVE_3167A58B36627372 , REFERENCE_3167A58B36627372 , NATIVE_1B158D1C9F34CEC9 , REFERENCE_1B158D1C9F34CEC9 , NATIVE_1E0C2FD00B128635 , REFERENCE_1E0C2FD00B128635 , NATIVE_39C78610E415EBCC , REFERENCE_39C78610E415EBCC , NATIVE_5D729D0972F02402 , REFERENCE_5D729D0972F02402 , NATIVE_858C1992FF7A9E5D , REFERENCE_858C1992FF7A9E5D , NATIVE_F54B1BB3B65AED52 , REFERENCE_F54B1BB3B65AED52 , NATIVE_D0F0F46DE8DB9CFC , REFERENCE_D0F0F46DE8DB9CFC , NATIVE_C099E7BB51A9E04C , REFERENCE_C099E7BB51A9E04C , NATIVE_D8363C12A7E5D149 , REFERENCE_D8363C12A7E5D149] , } , } ,);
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
