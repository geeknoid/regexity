//! Count workloads for related rust expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_rust_repeat_unicode_002";
regexity::regex!(
    Native0,
    "(?i)\\slib\\s*=\\s*[\"']([^\"']*)[\"']",
    dialect = Rust
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Native1, "(?i)key[_-]?[a-zA-Z0-9]{16,}", dialect = Rust);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Native2,
    "(?i)\\sno-default-lib\\s*=\\s*[\"']([^\"']*)[\"']",
    dialect = Rust
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Native3, "[\"'“”‘’][^\"'“”‘’]*[\"'“”‘’]", dialect = Rust);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Native4,
    "[({\\[<「『【〔［｛〈《][^(){}\\[\\]<>「」『』【】〔〕［］｛｝〈〉《》]*[)}\\]>」』】〕］｝〉》]",
    dialect = Rust
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Native5, "\\sviewBox=['\"](.+?)['\"]", dialect = Rust);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Native6, "\\sheight=['\"]([^%]+?)['\"]", dialect = Rust);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Native7, "\\swidth=['\"]([^%]+?)['\"]", dialect = Rust);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Native8, "\\son[a-z]+\\s*=", dialect = Rust);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Native9,
    "<([a-zA-Z_][a-zA-Z0-9_]*)>(.*?)</([a-zA-Z_][a-zA-Z0-9_]*)>",
    dialect = Rust
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Native10, "@([a-zA-Z][\\w:.+-]*)", dialect = Rust);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Native11,
    "<VersionPrefix>(\\d+\\.\\d+\\.\\d+)</VersionPrefix>",
    dialect = Rust
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Native12, "(?m),(\\s*[\\]}])", dialect = Rust);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Native13, "  (.*direct_url.json)", dialect = Rust);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Native14, "@(\\d[\\da-zA-Z\\-\\.]+)", dialect = Rust);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Native15,
    " ([^\\| ][^\\|]+[^\\| ]) +(\\| +[0-9]+ .+)",
    dialect = Rust
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Native16, "<Id>(urn:uuid:[^<]+)</Id>", dialect = Rust);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Native17,
    "src=\"(https://a-v2\\.sndcdn\\.com/assets/[^\"]+\\.js)\"",
    dialect = Rust
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Native18, "/\\* (.+?) \\*/", dialect = Rust);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Native19, "\\(([^)]+?)\\)", dialect = Rust);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Native20, "src: url\\((.+?)\\)", dialect = Rust);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Native21, "<title>(.+?)</title>", dialect = Rust);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Native22, ":([A-Za-z0-9_:.+-]+):`([^`]+)`", dialect = Rust);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Native23,
    "#if __HEXAGON_ARCH__ >= (\\d+)(.*)",
    dialect = Rust
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Native24, "/region/(?P<id>\\d+)", dialect = Rust);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Native25,
    "Extension host agent listening on (.+)",
    dialect = Rust
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Native26, "/mods/(\\d+)", dialect = Rust);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Native27, "suppress: ([\\w\\s,]+)", dialect = Rust);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Native28, "/track/(\\d+)", dialect = Rust);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Native29, "scan=(\\d+)", dialect = Rust);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Native30, "index scans: (\\d+)", dialect = Rust);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Native31, "#L(\\d+)", dialect = Rust);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 1499usize,
        id: "773319176ac508d3",
        pattern: "(?i)\\slib\\s*=\\s*[\"']([^\"']*)[\"']",
        engine: "Rust regex",
        url: "https://github.com/denoland/deno_lint/blob/2dd8ec6b3796d4ae3a455456fa63b22f123e5cab/src/rules/no_invalid_triple_slash_reference.rs#L102",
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
        index: 14069usize,
        id: "2c4eb0734852638b",
        pattern: "(?i)key[_-]?[a-zA-Z0-9]{16,}",
        engine: "Rust regex",
        url: "https://github.com/aaif-goose/goose/blob/8ae4e4ba02836529790f47109b8785e8b42843a7/crates/goose/src/posthog.rs#L520",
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
        index: 1500usize,
        id: "f532602bcf27760f",
        pattern: "(?i)\\sno-default-lib\\s*=\\s*[\"']([^\"']*)[\"']",
        engine: "Rust regex",
        url: "https://github.com/denoland/deno_lint/blob/2dd8ec6b3796d4ae3a455456fa63b22f123e5cab/src/rules/no_invalid_triple_slash_reference.rs#L104",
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
        index: 5334usize,
        id: "70fe4da22c6d1998",
        pattern: "[\"'“”‘’][^\"'“”‘’]*[\"'“”‘’]",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/6d86e6ff068fe8471c3d7a28e70f9144e7684e15/src/pipeline/src/etl/processor/digest.rs#L82",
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
        index: 5397usize,
        id: "fa5fad2017917237",
        pattern: "[({\\[<「『【〔［｛〈《][^(){}\\[\\]<>「」『』【】〔〕［］｛｝〈〉《》]*[)}\\]>」』】〕］｝〉》]",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/6d86e6ff068fe8471c3d7a28e70f9144e7684e15/src/pipeline/src/etl/processor/digest.rs#L83",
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
        index: 14017usize,
        id: "21d631223b8064ba",
        pattern: "\\sviewBox=['\"](.+?)['\"]",
        engine: "Rust regex",
        url: "https://github.com/vercel/next.js/blob/7421a868ad7eb878efcaa27cbc280b39e72ed757/turbopack/crates/turbopack-image/src/process/svg.rs#L35",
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
        index: 14016usize,
        id: "31b3d80d00604c1e",
        pattern: "\\sheight=['\"]([^%]+?)['\"]",
        engine: "Rust regex",
        url: "https://github.com/vercel/next.js/blob/7421a868ad7eb878efcaa27cbc280b39e72ed757/turbopack/crates/turbopack-image/src/process/svg.rs#L33",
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
        index: 14015usize,
        id: "ea15b4d5153db957",
        pattern: "\\swidth=['\"]([^%]+?)['\"]",
        engine: "Rust regex",
        url: "https://github.com/vercel/next.js/blob/7421a868ad7eb878efcaa27cbc280b39e72ed757/turbopack/crates/turbopack-image/src/process/svg.rs#L31",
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
        index: 14602usize,
        id: "df6d719a53be796e",
        pattern: "\\son[a-z]+\\s*=",
        engine: "Rust regex",
        url: "https://github.com/oriclabs/biolang/blob/51bc2129ada607c48e55e7a1a2cefcb6334fc21d/crates/bl-runtime/src/plot/spec.rs#L716",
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
        index: 14223usize,
        id: "c96a7eb9765ae756",
        pattern: "<([a-zA-Z_][a-zA-Z0-9_]*)>(.*?)</([a-zA-Z_][a-zA-Z0-9_]*)>",
        engine: "Rust regex",
        url: "https://github.com/Hmbown/CodeWhale/blob/53cfc37011c2e131c3e1dbd0f0845631b3634f37/crates/core/src/tool_parser.rs#L265",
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
        index: 14436usize,
        id: "650ae9444d0ebcb7",
        pattern: "@([a-zA-Z][\\w:.+-]*)",
        engine: "Rust regex",
        url: "https://github.com/mohammedbelgoumri/inkycap/blob/ac96e3f299e535c37fc9822a80ec62645db92090/src-tauri/src/typst_pipeline/bibliography.rs#L853",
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
        index: 4300usize,
        id: "56cc8371a29dbb1e",
        pattern: "<VersionPrefix>(\\d+\\.\\d+\\.\\d+)</VersionPrefix>",
        engine: "Rust regex",
        url: "https://github.com/apache/opendal/blob/55530e90e6a70e2420ccbd8aa64e36a0320f0125/dev/src/release/package.rs#L530",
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
        index: 14291usize,
        id: "8f4a955195047e98",
        pattern: "(?m),(\\s*[\\]}])",
        engine: "Rust regex",
        url: "https://github.com/clockworklabs/SpacetimeDB/blob/9e0d92412ff2248f401a8ad12d535f2b5ac30912/crates/cli/src/spacetime_config.rs#L936",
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
        index: 85usize,
        id: "39548c58eca9d4df",
        pattern: "  (.*direct_url.json)",
        engine: "Rust regex",
        url: "https://github.com/PyO3/maturin/blob/479658ad9bce22c6e4955b2e47182111c166e37c/src/develop/mod.rs#L325",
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
        index: 14217usize,
        id: "d5feee521ddafee2",
        pattern: "@(\\d[\\da-zA-Z\\-\\.]+)",
        engine: "Rust regex",
        url: "https://github.com/tauri-apps/tauri/blob/dd6befda925845fc74ca595d6d42de6c49580dd8/crates/tauri-cli/src/helpers/npm.rs#L272",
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
        index: 128usize,
        id: "fc12c9c9c4b1f86c",
        pattern: " ([^\\| ][^\\|]+[^\\| ]) +(\\| +[0-9]+ .+)",
        engine: "Rust regex",
        url: "https://github.com/dandavison/delta/blob/95a0e224f55ccfdf3a7d1278fdea98a3edb9fbf4/src/handlers/diff_stat.rs#L43",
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
        index: 14667usize,
        id: "ebebfece8743b6c6",
        pattern: "<Id>(urn:uuid:[^<]+)</Id>",
        engine: "Rust regex",
        url: "https://github.com/PostPerfection/dcpdoctor/blob/175b71cc99861b9da45b38454734f4316d66a93e/rust/crates/dcpdoctor-core/src/validators.rs#L1373",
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
        index: 14628usize,
        id: "0737c5fb363bec4e",
        pattern: "src=\"(https://a-v2\\.sndcdn\\.com/assets/[^\"]+\\.js)\"",
        engine: "Rust regex",
        url: "https://github.com/twofolp/tucus-playes/blob/4229fa7b53a7f648418adc5487c7344326345de6/src-tauri/src/lib.rs#L478",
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
        index: 14175usize,
        id: "1003446defa65ea0",
        pattern: "/\\* (.+?) \\*/",
        engine: "Rust regex",
        url: "https://github.com/vercel/next.js/blob/7421a868ad7eb878efcaa27cbc280b39e72ed757/crates/next-core/src/next_font/google/mod.rs#L512",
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
        index: 14763usize,
        id: "1a29f6c6fd262ade",
        pattern: "\\(([^)]+?)\\)",
        engine: "Rust regex",
        url: "https://github.com/akmathur1/Kiku-/blob/cd500ae0f50757d97935d37cc0a43f12261dffc6/src/normalize.rs#L711",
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
        index: 14176usize,
        id: "2f80780552404418",
        pattern: "src: url\\((.+?)\\)",
        engine: "Rust regex",
        url: "https://github.com/vercel/next.js/blob/7421a868ad7eb878efcaa27cbc280b39e72ed757/crates/next-core/src/next_font/google/mod.rs#L519",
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
        index: 4475usize,
        id: "d973565639d2f23f",
        pattern: "<title>(.+?)</title>",
        engine: "Rust regex",
        url: "https://github.com/PyO3/maturin/blob/479658ad9bce22c6e4955b2e47182111c166e37c/src/upload.rs#L611",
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
        index: 14359usize,
        id: "0807d416190d0aca",
        pattern: ":([A-Za-z0-9_:.+-]+):`([^`]+)`",
        engine: "Rust regex",
        url: "https://github.com/VeraTools/Vera/blob/6caae4c1f01da99fe89619b119c6dbd4268f29b7/crates/vera-core/src/parsing/sphinx.rs#L86",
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
        index: 14189usize,
        id: "57b6c1efdae73dc0",
        pattern: "#if __HEXAGON_ARCH__ >= (\\d+)(.*)",
        engine: "Rust regex",
        url: "https://github.com/rust-lang/rust/blob/6bb812b714cce8e08864b7b569303f25ab08eaad/library/stdarch/crates/stdarch-gen-hexagon/src/scalar.rs#L308",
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
        index: 3646usize,
        id: "00a73984cad77b0b",
        pattern: "/region/(?P<id>\\d+)",
        engine: "Rust regex",
        url: "https://github.com/tikv/tikv/blob/1ef0a1961c2f1647736730dfe72eefd8251ab778/src/server/status_server/mod.rs#L640",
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
        index: 14019usize,
        id: "02d6c29df7c65015",
        pattern: "Extension host agent listening on (.+)",
        engine: "Rust regex",
        url: "https://github.com/microsoft/vscode/blob/cd429513258458bcbe37b17fe714874197fe2adf/cli/src/tunnels/code_server.rs#L43",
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
        index: 14608usize,
        id: "09939278f5a6861c",
        pattern: "/mods/(\\d+)",
        engine: "Rust regex",
        url: "https://github.com/Blad3Mak3r/odin/blob/6a81dc935bf5ce6fdc53e07983796bca6133c75e/src/mods/nexus.rs#L137",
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
        index: 13785usize,
        id: "0f7acef86c3d5762",
        pattern: "suppress: ([\\w\\s,]+)",
        engine: "Rust regex",
        url: "https://github.com/VirusTotal/yara-x/blob/9c0b4168085018b4a7db7170fc8c05d9da94f34e/lib/src/compiler/wsh.rs#L91",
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
        index: 14643usize,
        id: "279629d4783b7876",
        pattern: "/track/(\\d+)",
        engine: "Rust regex",
        url: "https://github.com/twofolp/tucus-playes/blob/4229fa7b53a7f648418adc5487c7344326345de6/src-tauri/src/lib.rs#L3272",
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
        index: 14432usize,
        id: "4e293fa667ac6681",
        pattern: "scan=(\\d+)",
        engine: "Rust regex",
        url: "https://github.com/pgarrett-scripps/sage-plus/blob/8910b7ddd10aa9188627475b271d8c2954ccd82e/crates/sage-cli/src/runner/artifacts.rs#L493",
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
        index: 14236usize,
        id: "6917bf00db5db671",
        pattern: "index scans: (\\d+)",
        engine: "Rust regex",
        url: "https://github.com/PostHog/posthog/blob/bb9b07e671770c3fca26b2f1cc52a7a9000be94d/rust/pgcollector/src/logs/parse.rs#L318",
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
        index: 14187usize,
        id: "89a711f4e8c87902",
        pattern: "#L(\\d+)",
        engine: "Rust regex",
        url: "https://github.com/warpdotdev/warp/blob/066ec71b736fc3755e29f58f733deadbdac3d1af/crates/warp_util/src/path.rs#L62",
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
    fn setup_native_773319176ac508d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_773319176AC508D3,
        GROUP_NAME,
        "count_rust_i_slib_s_s_773319176ac508d3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_773319176ac508d3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_773319176ac508d3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_773319176ac508d3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_773319176ac508d3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_773319176ac508d3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_773319176ac508d3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_773319176ac508d3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_773319176ac508d3)]
    #[bench::space_run(args = (8usize), setup = setup_native_773319176ac508d3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_773319176ac508d3)]
    #[bench::alternating(args = (10usize), setup = setup_native_773319176ac508d3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_773319176ac508d3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_773319176ac508d3)]
    fn native_773319176ac508d3(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_773319176ac508d3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_773319176ac508d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_773319176AC508D3,
        GROUP_NAME,
        "count_rust_i_slib_s_s_773319176ac508d3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_773319176ac508d3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_773319176ac508d3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_773319176ac508d3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_773319176ac508d3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_773319176ac508d3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_773319176ac508d3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_773319176ac508d3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_773319176ac508d3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_773319176ac508d3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_773319176ac508d3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_773319176ac508d3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_773319176ac508d3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_773319176ac508d3)]
    fn reference_773319176ac508d3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_773319176ac508d3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2c4eb0734852638b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2C4EB0734852638B,
        GROUP_NAME,
        "count_rust_i_key_a_za_2c4eb0734852638b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2c4eb0734852638b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2c4eb0734852638b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2c4eb0734852638b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2c4eb0734852638b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2c4eb0734852638b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2c4eb0734852638b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2c4eb0734852638b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2c4eb0734852638b)]
    #[bench::space_run(args = (8usize), setup = setup_native_2c4eb0734852638b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2c4eb0734852638b)]
    #[bench::alternating(args = (10usize), setup = setup_native_2c4eb0734852638b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2c4eb0734852638b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2c4eb0734852638b)]
    fn native_2c4eb0734852638b(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2c4eb0734852638b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2c4eb0734852638b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2C4EB0734852638B,
        GROUP_NAME,
        "count_rust_i_key_a_za_2c4eb0734852638b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2c4eb0734852638b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2c4eb0734852638b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2c4eb0734852638b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2c4eb0734852638b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2c4eb0734852638b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2c4eb0734852638b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2c4eb0734852638b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2c4eb0734852638b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2c4eb0734852638b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2c4eb0734852638b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2c4eb0734852638b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2c4eb0734852638b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2c4eb0734852638b)]
    fn reference_2c4eb0734852638b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2c4eb0734852638b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f532602bcf27760f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F532602BCF27760F,
        GROUP_NAME,
        "count_rust_i_sno_default_lib_f532602bcf27760f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f532602bcf27760f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f532602bcf27760f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f532602bcf27760f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f532602bcf27760f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f532602bcf27760f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f532602bcf27760f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f532602bcf27760f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f532602bcf27760f)]
    #[bench::space_run(args = (8usize), setup = setup_native_f532602bcf27760f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f532602bcf27760f)]
    #[bench::alternating(args = (10usize), setup = setup_native_f532602bcf27760f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f532602bcf27760f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f532602bcf27760f)]
    fn native_f532602bcf27760f(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f532602bcf27760f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f532602bcf27760f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F532602BCF27760F,
        GROUP_NAME,
        "count_rust_i_sno_default_lib_f532602bcf27760f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f532602bcf27760f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f532602bcf27760f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f532602bcf27760f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f532602bcf27760f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f532602bcf27760f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f532602bcf27760f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f532602bcf27760f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f532602bcf27760f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f532602bcf27760f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f532602bcf27760f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f532602bcf27760f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f532602bcf27760f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f532602bcf27760f)]
    fn reference_f532602bcf27760f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f532602bcf27760f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_70fe4da22c6d1998(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_70FE4DA22C6D1998,
        GROUP_NAME,
        "count_rust_pattern_70fe4da22c6d1998"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_70fe4da22c6d1998)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_70fe4da22c6d1998)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_70fe4da22c6d1998)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_70fe4da22c6d1998)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_70fe4da22c6d1998)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_70fe4da22c6d1998)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_70fe4da22c6d1998)]
    #[bench::zero_run(args = (7usize), setup = setup_native_70fe4da22c6d1998)]
    #[bench::space_run(args = (8usize), setup = setup_native_70fe4da22c6d1998)]
    #[bench::newline_run(args = (9usize), setup = setup_native_70fe4da22c6d1998)]
    #[bench::alternating(args = (10usize), setup = setup_native_70fe4da22c6d1998)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_70fe4da22c6d1998)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_70fe4da22c6d1998)]
    fn native_70fe4da22c6d1998(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_70fe4da22c6d1998"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_70fe4da22c6d1998(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_70FE4DA22C6D1998,
        GROUP_NAME,
        "count_rust_pattern_70fe4da22c6d1998"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_70fe4da22c6d1998)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_70fe4da22c6d1998)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_70fe4da22c6d1998)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_70fe4da22c6d1998)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_70fe4da22c6d1998)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_70fe4da22c6d1998)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_70fe4da22c6d1998)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_70fe4da22c6d1998)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_70fe4da22c6d1998)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_70fe4da22c6d1998)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_70fe4da22c6d1998)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_70fe4da22c6d1998)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_70fe4da22c6d1998)]
    fn reference_70fe4da22c6d1998(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_70fe4da22c6d1998"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fa5fad2017917237(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FA5FAD2017917237,
        GROUP_NAME,
        "count_rust_pattern_fa5fad2017917237"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fa5fad2017917237)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fa5fad2017917237)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fa5fad2017917237)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fa5fad2017917237)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fa5fad2017917237)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fa5fad2017917237)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fa5fad2017917237)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fa5fad2017917237)]
    #[bench::space_run(args = (8usize), setup = setup_native_fa5fad2017917237)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fa5fad2017917237)]
    #[bench::alternating(args = (10usize), setup = setup_native_fa5fad2017917237)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fa5fad2017917237)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fa5fad2017917237)]
    fn native_fa5fad2017917237(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fa5fad2017917237"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fa5fad2017917237(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FA5FAD2017917237,
        GROUP_NAME,
        "count_rust_pattern_fa5fad2017917237"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fa5fad2017917237)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fa5fad2017917237)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fa5fad2017917237)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fa5fad2017917237)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fa5fad2017917237)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fa5fad2017917237)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fa5fad2017917237)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fa5fad2017917237)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fa5fad2017917237)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fa5fad2017917237)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fa5fad2017917237)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fa5fad2017917237)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fa5fad2017917237)]
    fn reference_fa5fad2017917237(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fa5fad2017917237"
        );
        std::hint::black_box(result)
    }
    fn setup_native_21d631223b8064ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_21D631223B8064BA,
        GROUP_NAME,
        "count_rust_sviewbox_21d631223b8064ba"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_21d631223b8064ba)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_21d631223b8064ba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_21d631223b8064ba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_21d631223b8064ba)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_21d631223b8064ba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_21d631223b8064ba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_21d631223b8064ba)]
    #[bench::zero_run(args = (7usize), setup = setup_native_21d631223b8064ba)]
    #[bench::space_run(args = (8usize), setup = setup_native_21d631223b8064ba)]
    #[bench::newline_run(args = (9usize), setup = setup_native_21d631223b8064ba)]
    #[bench::alternating(args = (10usize), setup = setup_native_21d631223b8064ba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_21d631223b8064ba)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_21d631223b8064ba)]
    fn native_21d631223b8064ba(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_21d631223b8064ba"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_21d631223b8064ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_21D631223B8064BA,
        GROUP_NAME,
        "count_rust_sviewbox_21d631223b8064ba"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_21d631223b8064ba)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_21d631223b8064ba)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_21d631223b8064ba)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_21d631223b8064ba)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_21d631223b8064ba)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_21d631223b8064ba)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_21d631223b8064ba)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_21d631223b8064ba)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_21d631223b8064ba)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_21d631223b8064ba)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_21d631223b8064ba)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_21d631223b8064ba)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_21d631223b8064ba)]
    fn reference_21d631223b8064ba(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_21d631223b8064ba"
        );
        std::hint::black_box(result)
    }
    fn setup_native_31b3d80d00604c1e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_31B3D80D00604C1E,
        GROUP_NAME,
        "count_rust_sheight_31b3d80d00604c1e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_31b3d80d00604c1e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_31b3d80d00604c1e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_31b3d80d00604c1e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_31b3d80d00604c1e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_31b3d80d00604c1e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_31b3d80d00604c1e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_31b3d80d00604c1e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_31b3d80d00604c1e)]
    #[bench::space_run(args = (8usize), setup = setup_native_31b3d80d00604c1e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_31b3d80d00604c1e)]
    #[bench::alternating(args = (10usize), setup = setup_native_31b3d80d00604c1e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_31b3d80d00604c1e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_31b3d80d00604c1e)]
    fn native_31b3d80d00604c1e(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_31b3d80d00604c1e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_31b3d80d00604c1e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_31B3D80D00604C1E,
        GROUP_NAME,
        "count_rust_sheight_31b3d80d00604c1e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_31b3d80d00604c1e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_31b3d80d00604c1e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_31b3d80d00604c1e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_31b3d80d00604c1e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_31b3d80d00604c1e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_31b3d80d00604c1e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_31b3d80d00604c1e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_31b3d80d00604c1e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_31b3d80d00604c1e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_31b3d80d00604c1e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_31b3d80d00604c1e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_31b3d80d00604c1e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_31b3d80d00604c1e)]
    fn reference_31b3d80d00604c1e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_31b3d80d00604c1e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ea15b4d5153db957(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EA15B4D5153DB957,
        GROUP_NAME,
        "count_rust_swidth_ea15b4d5153db957"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ea15b4d5153db957)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ea15b4d5153db957)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ea15b4d5153db957)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ea15b4d5153db957)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ea15b4d5153db957)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ea15b4d5153db957)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ea15b4d5153db957)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ea15b4d5153db957)]
    #[bench::space_run(args = (8usize), setup = setup_native_ea15b4d5153db957)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ea15b4d5153db957)]
    #[bench::alternating(args = (10usize), setup = setup_native_ea15b4d5153db957)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ea15b4d5153db957)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ea15b4d5153db957)]
    fn native_ea15b4d5153db957(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ea15b4d5153db957"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ea15b4d5153db957(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EA15B4D5153DB957,
        GROUP_NAME,
        "count_rust_swidth_ea15b4d5153db957"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ea15b4d5153db957)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ea15b4d5153db957)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ea15b4d5153db957)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ea15b4d5153db957)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ea15b4d5153db957)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ea15b4d5153db957)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ea15b4d5153db957)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ea15b4d5153db957)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ea15b4d5153db957)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ea15b4d5153db957)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ea15b4d5153db957)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ea15b4d5153db957)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ea15b4d5153db957)]
    fn reference_ea15b4d5153db957(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ea15b4d5153db957"
        );
        std::hint::black_box(result)
    }
    fn setup_native_df6d719a53be796e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DF6D719A53BE796E,
        GROUP_NAME,
        "count_rust_son_a_z_s_df6d719a53be796e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_df6d719a53be796e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_df6d719a53be796e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_df6d719a53be796e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_df6d719a53be796e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_df6d719a53be796e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_df6d719a53be796e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_df6d719a53be796e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_df6d719a53be796e)]
    #[bench::space_run(args = (8usize), setup = setup_native_df6d719a53be796e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_df6d719a53be796e)]
    #[bench::alternating(args = (10usize), setup = setup_native_df6d719a53be796e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_df6d719a53be796e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_df6d719a53be796e)]
    fn native_df6d719a53be796e(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_df6d719a53be796e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_df6d719a53be796e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DF6D719A53BE796E,
        GROUP_NAME,
        "count_rust_son_a_z_s_df6d719a53be796e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_df6d719a53be796e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_df6d719a53be796e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_df6d719a53be796e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_df6d719a53be796e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_df6d719a53be796e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_df6d719a53be796e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_df6d719a53be796e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_df6d719a53be796e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_df6d719a53be796e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_df6d719a53be796e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_df6d719a53be796e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_df6d719a53be796e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_df6d719a53be796e)]
    fn reference_df6d719a53be796e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_df6d719a53be796e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c96a7eb9765ae756(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C96A7EB9765AE756,
        GROUP_NAME,
        "count_rust_a_za_z_a_c96a7eb9765ae756"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c96a7eb9765ae756)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c96a7eb9765ae756)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c96a7eb9765ae756)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c96a7eb9765ae756)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c96a7eb9765ae756)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c96a7eb9765ae756)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c96a7eb9765ae756)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c96a7eb9765ae756)]
    #[bench::space_run(args = (8usize), setup = setup_native_c96a7eb9765ae756)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c96a7eb9765ae756)]
    #[bench::alternating(args = (10usize), setup = setup_native_c96a7eb9765ae756)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c96a7eb9765ae756)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c96a7eb9765ae756)]
    fn native_c96a7eb9765ae756(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c96a7eb9765ae756"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c96a7eb9765ae756(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C96A7EB9765AE756,
        GROUP_NAME,
        "count_rust_a_za_z_a_c96a7eb9765ae756"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c96a7eb9765ae756)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c96a7eb9765ae756)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c96a7eb9765ae756)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c96a7eb9765ae756)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c96a7eb9765ae756)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c96a7eb9765ae756)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c96a7eb9765ae756)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c96a7eb9765ae756)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c96a7eb9765ae756)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c96a7eb9765ae756)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c96a7eb9765ae756)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c96a7eb9765ae756)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c96a7eb9765ae756)]
    fn reference_c96a7eb9765ae756(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c96a7eb9765ae756"
        );
        std::hint::black_box(result)
    }
    fn setup_native_650ae9444d0ebcb7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_650AE9444D0EBCB7,
        GROUP_NAME,
        "count_rust_a_za_z_w_650ae9444d0ebcb7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_650ae9444d0ebcb7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_650ae9444d0ebcb7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_650ae9444d0ebcb7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_650ae9444d0ebcb7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_650ae9444d0ebcb7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_650ae9444d0ebcb7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_650ae9444d0ebcb7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_650ae9444d0ebcb7)]
    #[bench::space_run(args = (8usize), setup = setup_native_650ae9444d0ebcb7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_650ae9444d0ebcb7)]
    #[bench::alternating(args = (10usize), setup = setup_native_650ae9444d0ebcb7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_650ae9444d0ebcb7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_650ae9444d0ebcb7)]
    fn native_650ae9444d0ebcb7(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_650ae9444d0ebcb7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_650ae9444d0ebcb7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_650AE9444D0EBCB7,
        GROUP_NAME,
        "count_rust_a_za_z_w_650ae9444d0ebcb7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_650ae9444d0ebcb7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_650ae9444d0ebcb7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_650ae9444d0ebcb7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_650ae9444d0ebcb7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_650ae9444d0ebcb7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_650ae9444d0ebcb7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_650ae9444d0ebcb7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_650ae9444d0ebcb7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_650ae9444d0ebcb7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_650ae9444d0ebcb7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_650ae9444d0ebcb7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_650ae9444d0ebcb7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_650ae9444d0ebcb7)]
    fn reference_650ae9444d0ebcb7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_650ae9444d0ebcb7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_56cc8371a29dbb1e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_56CC8371A29DBB1E,
        GROUP_NAME,
        "count_rust_versionprefix_d_d_d_56cc8371a29dbb1e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_56cc8371a29dbb1e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_56cc8371a29dbb1e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_56cc8371a29dbb1e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_56cc8371a29dbb1e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_56cc8371a29dbb1e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_56cc8371a29dbb1e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_56cc8371a29dbb1e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_56cc8371a29dbb1e)]
    #[bench::space_run(args = (8usize), setup = setup_native_56cc8371a29dbb1e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_56cc8371a29dbb1e)]
    #[bench::alternating(args = (10usize), setup = setup_native_56cc8371a29dbb1e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_56cc8371a29dbb1e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_56cc8371a29dbb1e)]
    fn native_56cc8371a29dbb1e(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_56cc8371a29dbb1e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_56cc8371a29dbb1e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_56CC8371A29DBB1E,
        GROUP_NAME,
        "count_rust_versionprefix_d_d_d_56cc8371a29dbb1e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_56cc8371a29dbb1e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_56cc8371a29dbb1e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_56cc8371a29dbb1e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_56cc8371a29dbb1e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_56cc8371a29dbb1e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_56cc8371a29dbb1e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_56cc8371a29dbb1e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_56cc8371a29dbb1e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_56cc8371a29dbb1e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_56cc8371a29dbb1e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_56cc8371a29dbb1e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_56cc8371a29dbb1e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_56cc8371a29dbb1e)]
    fn reference_56cc8371a29dbb1e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_56cc8371a29dbb1e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8f4a955195047e98(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_8F4A955195047E98, GROUP_NAME, "count_rust_m_s_8f4a955195047e98")]
    #[bench::empty(args = (0usize), setup = setup_native_8f4a955195047e98)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8f4a955195047e98)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8f4a955195047e98)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8f4a955195047e98)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8f4a955195047e98)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8f4a955195047e98)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8f4a955195047e98)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8f4a955195047e98)]
    #[bench::space_run(args = (8usize), setup = setup_native_8f4a955195047e98)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8f4a955195047e98)]
    #[bench::alternating(args = (10usize), setup = setup_native_8f4a955195047e98)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8f4a955195047e98)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8f4a955195047e98)]
    fn native_8f4a955195047e98(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8f4a955195047e98"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8f4a955195047e98(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8F4A955195047E98,
        GROUP_NAME,
        "count_rust_m_s_8f4a955195047e98"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8f4a955195047e98)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8f4a955195047e98)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8f4a955195047e98)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8f4a955195047e98)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8f4a955195047e98)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8f4a955195047e98)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8f4a955195047e98)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8f4a955195047e98)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8f4a955195047e98)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8f4a955195047e98)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8f4a955195047e98)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8f4a955195047e98)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8f4a955195047e98)]
    fn reference_8f4a955195047e98(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8f4a955195047e98"
        );
        std::hint::black_box(result)
    }
    fn setup_native_39548c58eca9d4df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_39548C58ECA9D4DF,
        GROUP_NAME,
        "count_rust_direct_url_json_39548c58eca9d4df"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_39548c58eca9d4df)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_39548c58eca9d4df)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_39548c58eca9d4df)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_39548c58eca9d4df)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_39548c58eca9d4df)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_39548c58eca9d4df)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_39548c58eca9d4df)]
    #[bench::zero_run(args = (7usize), setup = setup_native_39548c58eca9d4df)]
    #[bench::space_run(args = (8usize), setup = setup_native_39548c58eca9d4df)]
    #[bench::newline_run(args = (9usize), setup = setup_native_39548c58eca9d4df)]
    #[bench::alternating(args = (10usize), setup = setup_native_39548c58eca9d4df)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_39548c58eca9d4df)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_39548c58eca9d4df)]
    fn native_39548c58eca9d4df(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_39548c58eca9d4df"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_39548c58eca9d4df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_39548C58ECA9D4DF,
        GROUP_NAME,
        "count_rust_direct_url_json_39548c58eca9d4df"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_39548c58eca9d4df)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_39548c58eca9d4df)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_39548c58eca9d4df)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_39548c58eca9d4df)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_39548c58eca9d4df)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_39548c58eca9d4df)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_39548c58eca9d4df)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_39548c58eca9d4df)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_39548c58eca9d4df)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_39548c58eca9d4df)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_39548c58eca9d4df)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_39548c58eca9d4df)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_39548c58eca9d4df)]
    fn reference_39548c58eca9d4df(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_39548c58eca9d4df"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d5feee521ddafee2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D5FEEE521DDAFEE2,
        GROUP_NAME,
        "count_rust_d_da_za_z_d5feee521ddafee2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d5feee521ddafee2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d5feee521ddafee2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d5feee521ddafee2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d5feee521ddafee2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d5feee521ddafee2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d5feee521ddafee2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d5feee521ddafee2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d5feee521ddafee2)]
    #[bench::space_run(args = (8usize), setup = setup_native_d5feee521ddafee2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d5feee521ddafee2)]
    #[bench::alternating(args = (10usize), setup = setup_native_d5feee521ddafee2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d5feee521ddafee2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d5feee521ddafee2)]
    fn native_d5feee521ddafee2(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d5feee521ddafee2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d5feee521ddafee2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D5FEEE521DDAFEE2,
        GROUP_NAME,
        "count_rust_d_da_za_z_d5feee521ddafee2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d5feee521ddafee2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d5feee521ddafee2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d5feee521ddafee2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d5feee521ddafee2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d5feee521ddafee2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d5feee521ddafee2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d5feee521ddafee2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d5feee521ddafee2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d5feee521ddafee2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d5feee521ddafee2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d5feee521ddafee2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d5feee521ddafee2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d5feee521ddafee2)]
    fn reference_d5feee521ddafee2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d5feee521ddafee2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fc12c9c9c4b1f86c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_FC12C9C9C4B1F86C, GROUP_NAME, "count_rust_0_9_fc12c9c9c4b1f86c")]
    #[bench::empty(args = (0usize), setup = setup_native_fc12c9c9c4b1f86c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fc12c9c9c4b1f86c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fc12c9c9c4b1f86c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fc12c9c9c4b1f86c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fc12c9c9c4b1f86c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fc12c9c9c4b1f86c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fc12c9c9c4b1f86c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fc12c9c9c4b1f86c)]
    #[bench::space_run(args = (8usize), setup = setup_native_fc12c9c9c4b1f86c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fc12c9c9c4b1f86c)]
    #[bench::alternating(args = (10usize), setup = setup_native_fc12c9c9c4b1f86c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fc12c9c9c4b1f86c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fc12c9c9c4b1f86c)]
    fn native_fc12c9c9c4b1f86c(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fc12c9c9c4b1f86c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fc12c9c9c4b1f86c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FC12C9C9C4B1F86C,
        GROUP_NAME,
        "count_rust_0_9_fc12c9c9c4b1f86c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fc12c9c9c4b1f86c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fc12c9c9c4b1f86c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fc12c9c9c4b1f86c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fc12c9c9c4b1f86c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fc12c9c9c4b1f86c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fc12c9c9c4b1f86c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fc12c9c9c4b1f86c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fc12c9c9c4b1f86c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fc12c9c9c4b1f86c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fc12c9c9c4b1f86c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fc12c9c9c4b1f86c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fc12c9c9c4b1f86c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fc12c9c9c4b1f86c)]
    fn reference_fc12c9c9c4b1f86c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fc12c9c9c4b1f86c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ebebfece8743b6c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EBEBFECE8743B6C6,
        GROUP_NAME,
        "count_rust_id_urn_uuid_id_ebebfece8743b6c6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ebebfece8743b6c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ebebfece8743b6c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ebebfece8743b6c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ebebfece8743b6c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ebebfece8743b6c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ebebfece8743b6c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ebebfece8743b6c6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ebebfece8743b6c6)]
    #[bench::space_run(args = (8usize), setup = setup_native_ebebfece8743b6c6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ebebfece8743b6c6)]
    #[bench::alternating(args = (10usize), setup = setup_native_ebebfece8743b6c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ebebfece8743b6c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ebebfece8743b6c6)]
    fn native_ebebfece8743b6c6(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ebebfece8743b6c6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ebebfece8743b6c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EBEBFECE8743B6C6,
        GROUP_NAME,
        "count_rust_id_urn_uuid_id_ebebfece8743b6c6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ebebfece8743b6c6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ebebfece8743b6c6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ebebfece8743b6c6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ebebfece8743b6c6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ebebfece8743b6c6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ebebfece8743b6c6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ebebfece8743b6c6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ebebfece8743b6c6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ebebfece8743b6c6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ebebfece8743b6c6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ebebfece8743b6c6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ebebfece8743b6c6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ebebfece8743b6c6)]
    fn reference_ebebfece8743b6c6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ebebfece8743b6c6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0737c5fb363bec4e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0737C5FB363BEC4E,
        GROUP_NAME,
        "count_rust_src_https_a_v2_0737c5fb363bec4e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0737c5fb363bec4e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0737c5fb363bec4e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0737c5fb363bec4e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0737c5fb363bec4e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0737c5fb363bec4e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0737c5fb363bec4e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0737c5fb363bec4e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0737c5fb363bec4e)]
    #[bench::space_run(args = (8usize), setup = setup_native_0737c5fb363bec4e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0737c5fb363bec4e)]
    #[bench::alternating(args = (10usize), setup = setup_native_0737c5fb363bec4e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0737c5fb363bec4e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0737c5fb363bec4e)]
    fn native_0737c5fb363bec4e(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0737c5fb363bec4e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0737c5fb363bec4e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0737C5FB363BEC4E,
        GROUP_NAME,
        "count_rust_src_https_a_v2_0737c5fb363bec4e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0737c5fb363bec4e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0737c5fb363bec4e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0737c5fb363bec4e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0737c5fb363bec4e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0737c5fb363bec4e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0737c5fb363bec4e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0737c5fb363bec4e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0737c5fb363bec4e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0737c5fb363bec4e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0737c5fb363bec4e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0737c5fb363bec4e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0737c5fb363bec4e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0737c5fb363bec4e)]
    fn reference_0737c5fb363bec4e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0737c5fb363bec4e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1003446defa65ea0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1003446DEFA65EA0,
        GROUP_NAME,
        "count_rust_pattern_1003446defa65ea0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1003446defa65ea0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1003446defa65ea0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1003446defa65ea0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1003446defa65ea0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1003446defa65ea0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1003446defa65ea0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1003446defa65ea0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1003446defa65ea0)]
    #[bench::space_run(args = (8usize), setup = setup_native_1003446defa65ea0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1003446defa65ea0)]
    #[bench::alternating(args = (10usize), setup = setup_native_1003446defa65ea0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1003446defa65ea0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1003446defa65ea0)]
    fn native_1003446defa65ea0(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1003446defa65ea0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1003446defa65ea0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1003446DEFA65EA0,
        GROUP_NAME,
        "count_rust_pattern_1003446defa65ea0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1003446defa65ea0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1003446defa65ea0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1003446defa65ea0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1003446defa65ea0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1003446defa65ea0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1003446defa65ea0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1003446defa65ea0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1003446defa65ea0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1003446defa65ea0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1003446defa65ea0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1003446defa65ea0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1003446defa65ea0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1003446defa65ea0)]
    fn reference_1003446defa65ea0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1003446defa65ea0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1a29f6c6fd262ade(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1A29F6C6FD262ADE,
        GROUP_NAME,
        "count_rust_pattern_1a29f6c6fd262ade"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1a29f6c6fd262ade)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1a29f6c6fd262ade)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1a29f6c6fd262ade)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1a29f6c6fd262ade)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1a29f6c6fd262ade)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1a29f6c6fd262ade)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1a29f6c6fd262ade)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1a29f6c6fd262ade)]
    #[bench::space_run(args = (8usize), setup = setup_native_1a29f6c6fd262ade)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1a29f6c6fd262ade)]
    #[bench::alternating(args = (10usize), setup = setup_native_1a29f6c6fd262ade)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1a29f6c6fd262ade)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1a29f6c6fd262ade)]
    fn native_1a29f6c6fd262ade(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1a29f6c6fd262ade"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1a29f6c6fd262ade(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1A29F6C6FD262ADE,
        GROUP_NAME,
        "count_rust_pattern_1a29f6c6fd262ade"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1a29f6c6fd262ade)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1a29f6c6fd262ade)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1a29f6c6fd262ade)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1a29f6c6fd262ade)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1a29f6c6fd262ade)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1a29f6c6fd262ade)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1a29f6c6fd262ade)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1a29f6c6fd262ade)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1a29f6c6fd262ade)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1a29f6c6fd262ade)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1a29f6c6fd262ade)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1a29f6c6fd262ade)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1a29f6c6fd262ade)]
    fn reference_1a29f6c6fd262ade(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1a29f6c6fd262ade"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2f80780552404418(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2F80780552404418,
        GROUP_NAME,
        "count_rust_src_url_2f80780552404418"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2f80780552404418)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2f80780552404418)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2f80780552404418)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2f80780552404418)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2f80780552404418)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2f80780552404418)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2f80780552404418)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2f80780552404418)]
    #[bench::space_run(args = (8usize), setup = setup_native_2f80780552404418)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2f80780552404418)]
    #[bench::alternating(args = (10usize), setup = setup_native_2f80780552404418)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2f80780552404418)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2f80780552404418)]
    fn native_2f80780552404418(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2f80780552404418"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2f80780552404418(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2F80780552404418,
        GROUP_NAME,
        "count_rust_src_url_2f80780552404418"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2f80780552404418)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2f80780552404418)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2f80780552404418)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2f80780552404418)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2f80780552404418)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2f80780552404418)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2f80780552404418)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2f80780552404418)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2f80780552404418)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2f80780552404418)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2f80780552404418)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2f80780552404418)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2f80780552404418)]
    fn reference_2f80780552404418(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2f80780552404418"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d973565639d2f23f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D973565639D2F23F,
        GROUP_NAME,
        "count_rust_title_title_d973565639d2f23f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d973565639d2f23f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d973565639d2f23f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d973565639d2f23f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d973565639d2f23f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d973565639d2f23f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d973565639d2f23f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d973565639d2f23f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d973565639d2f23f)]
    #[bench::space_run(args = (8usize), setup = setup_native_d973565639d2f23f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d973565639d2f23f)]
    #[bench::alternating(args = (10usize), setup = setup_native_d973565639d2f23f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d973565639d2f23f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d973565639d2f23f)]
    fn native_d973565639d2f23f(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d973565639d2f23f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d973565639d2f23f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D973565639D2F23F,
        GROUP_NAME,
        "count_rust_title_title_d973565639d2f23f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d973565639d2f23f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d973565639d2f23f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d973565639d2f23f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d973565639d2f23f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d973565639d2f23f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d973565639d2f23f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d973565639d2f23f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d973565639d2f23f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d973565639d2f23f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d973565639d2f23f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d973565639d2f23f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d973565639d2f23f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d973565639d2f23f)]
    fn reference_d973565639d2f23f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d973565639d2f23f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0807d416190d0aca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0807D416190D0ACA,
        GROUP_NAME,
        "count_rust_a_za_z0_9_0807d416190d0aca"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0807d416190d0aca)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0807d416190d0aca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0807d416190d0aca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0807d416190d0aca)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0807d416190d0aca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0807d416190d0aca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0807d416190d0aca)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0807d416190d0aca)]
    #[bench::space_run(args = (8usize), setup = setup_native_0807d416190d0aca)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0807d416190d0aca)]
    #[bench::alternating(args = (10usize), setup = setup_native_0807d416190d0aca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0807d416190d0aca)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0807d416190d0aca)]
    fn native_0807d416190d0aca(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0807d416190d0aca"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0807d416190d0aca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0807D416190D0ACA,
        GROUP_NAME,
        "count_rust_a_za_z0_9_0807d416190d0aca"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0807d416190d0aca)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0807d416190d0aca)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0807d416190d0aca)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0807d416190d0aca)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0807d416190d0aca)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0807d416190d0aca)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0807d416190d0aca)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0807d416190d0aca)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0807d416190d0aca)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0807d416190d0aca)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0807d416190d0aca)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0807d416190d0aca)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0807d416190d0aca)]
    fn reference_0807d416190d0aca(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0807d416190d0aca"
        );
        std::hint::black_box(result)
    }
    fn setup_native_57b6c1efdae73dc0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_57B6C1EFDAE73DC0,
        GROUP_NAME,
        "count_rust_if_hexagon_arch_d_57b6c1efdae73dc0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_57b6c1efdae73dc0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_57b6c1efdae73dc0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_57b6c1efdae73dc0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_57b6c1efdae73dc0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_57b6c1efdae73dc0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_57b6c1efdae73dc0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_57b6c1efdae73dc0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_57b6c1efdae73dc0)]
    #[bench::space_run(args = (8usize), setup = setup_native_57b6c1efdae73dc0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_57b6c1efdae73dc0)]
    #[bench::alternating(args = (10usize), setup = setup_native_57b6c1efdae73dc0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_57b6c1efdae73dc0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_57b6c1efdae73dc0)]
    fn native_57b6c1efdae73dc0(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_57b6c1efdae73dc0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_57b6c1efdae73dc0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_57B6C1EFDAE73DC0,
        GROUP_NAME,
        "count_rust_if_hexagon_arch_d_57b6c1efdae73dc0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_57b6c1efdae73dc0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_57b6c1efdae73dc0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_57b6c1efdae73dc0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_57b6c1efdae73dc0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_57b6c1efdae73dc0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_57b6c1efdae73dc0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_57b6c1efdae73dc0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_57b6c1efdae73dc0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_57b6c1efdae73dc0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_57b6c1efdae73dc0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_57b6c1efdae73dc0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_57b6c1efdae73dc0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_57b6c1efdae73dc0)]
    fn reference_57b6c1efdae73dc0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_57b6c1efdae73dc0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_00a73984cad77b0b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_00A73984CAD77B0B,
        GROUP_NAME,
        "count_rust_region_p_id_d_00a73984cad77b0b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_00a73984cad77b0b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_00a73984cad77b0b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_00a73984cad77b0b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_00a73984cad77b0b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_00a73984cad77b0b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_00a73984cad77b0b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_00a73984cad77b0b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_00a73984cad77b0b)]
    #[bench::space_run(args = (8usize), setup = setup_native_00a73984cad77b0b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_00a73984cad77b0b)]
    #[bench::alternating(args = (10usize), setup = setup_native_00a73984cad77b0b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_00a73984cad77b0b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_00a73984cad77b0b)]
    fn native_00a73984cad77b0b(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_00a73984cad77b0b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_00a73984cad77b0b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_00A73984CAD77B0B,
        GROUP_NAME,
        "count_rust_region_p_id_d_00a73984cad77b0b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_00a73984cad77b0b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_00a73984cad77b0b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_00a73984cad77b0b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_00a73984cad77b0b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_00a73984cad77b0b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_00a73984cad77b0b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_00a73984cad77b0b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_00a73984cad77b0b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_00a73984cad77b0b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_00a73984cad77b0b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_00a73984cad77b0b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_00a73984cad77b0b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_00a73984cad77b0b)]
    fn reference_00a73984cad77b0b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_00a73984cad77b0b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_02d6c29df7c65015(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_02D6C29DF7C65015,
        GROUP_NAME,
        "count_rust_extension_host_agent_listeni_02d6c29df7c65015"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_02d6c29df7c65015)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_02d6c29df7c65015)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_02d6c29df7c65015)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_02d6c29df7c65015)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_02d6c29df7c65015)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_02d6c29df7c65015)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_02d6c29df7c65015)]
    #[bench::zero_run(args = (7usize), setup = setup_native_02d6c29df7c65015)]
    #[bench::space_run(args = (8usize), setup = setup_native_02d6c29df7c65015)]
    #[bench::newline_run(args = (9usize), setup = setup_native_02d6c29df7c65015)]
    #[bench::alternating(args = (10usize), setup = setup_native_02d6c29df7c65015)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_02d6c29df7c65015)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_02d6c29df7c65015)]
    fn native_02d6c29df7c65015(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_02d6c29df7c65015"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_02d6c29df7c65015(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_02D6C29DF7C65015,
        GROUP_NAME,
        "count_rust_extension_host_agent_listeni_02d6c29df7c65015"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_02d6c29df7c65015)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_02d6c29df7c65015)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_02d6c29df7c65015)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_02d6c29df7c65015)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_02d6c29df7c65015)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_02d6c29df7c65015)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_02d6c29df7c65015)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_02d6c29df7c65015)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_02d6c29df7c65015)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_02d6c29df7c65015)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_02d6c29df7c65015)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_02d6c29df7c65015)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_02d6c29df7c65015)]
    fn reference_02d6c29df7c65015(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_02d6c29df7c65015"
        );
        std::hint::black_box(result)
    }
    fn setup_native_09939278f5a6861c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_09939278F5A6861C,
        GROUP_NAME,
        "count_rust_mods_d_09939278f5a6861c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_09939278f5a6861c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_09939278f5a6861c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_09939278f5a6861c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_09939278f5a6861c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_09939278f5a6861c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_09939278f5a6861c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_09939278f5a6861c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_09939278f5a6861c)]
    #[bench::space_run(args = (8usize), setup = setup_native_09939278f5a6861c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_09939278f5a6861c)]
    #[bench::alternating(args = (10usize), setup = setup_native_09939278f5a6861c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_09939278f5a6861c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_09939278f5a6861c)]
    fn native_09939278f5a6861c(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_09939278f5a6861c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_09939278f5a6861c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_09939278F5A6861C,
        GROUP_NAME,
        "count_rust_mods_d_09939278f5a6861c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_09939278f5a6861c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_09939278f5a6861c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_09939278f5a6861c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_09939278f5a6861c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_09939278f5a6861c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_09939278f5a6861c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_09939278f5a6861c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_09939278f5a6861c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_09939278f5a6861c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_09939278f5a6861c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_09939278f5a6861c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_09939278f5a6861c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_09939278f5a6861c)]
    fn reference_09939278f5a6861c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_09939278f5a6861c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0f7acef86c3d5762(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0F7ACEF86C3D5762,
        GROUP_NAME,
        "count_rust_suppress_w_s_0f7acef86c3d5762"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0f7acef86c3d5762)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0f7acef86c3d5762)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0f7acef86c3d5762)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0f7acef86c3d5762)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0f7acef86c3d5762)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0f7acef86c3d5762)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0f7acef86c3d5762)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0f7acef86c3d5762)]
    #[bench::space_run(args = (8usize), setup = setup_native_0f7acef86c3d5762)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0f7acef86c3d5762)]
    #[bench::alternating(args = (10usize), setup = setup_native_0f7acef86c3d5762)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0f7acef86c3d5762)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0f7acef86c3d5762)]
    fn native_0f7acef86c3d5762(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0f7acef86c3d5762"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0f7acef86c3d5762(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0F7ACEF86C3D5762,
        GROUP_NAME,
        "count_rust_suppress_w_s_0f7acef86c3d5762"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0f7acef86c3d5762)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0f7acef86c3d5762)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0f7acef86c3d5762)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0f7acef86c3d5762)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0f7acef86c3d5762)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0f7acef86c3d5762)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0f7acef86c3d5762)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0f7acef86c3d5762)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0f7acef86c3d5762)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0f7acef86c3d5762)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0f7acef86c3d5762)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0f7acef86c3d5762)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0f7acef86c3d5762)]
    fn reference_0f7acef86c3d5762(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0f7acef86c3d5762"
        );
        std::hint::black_box(result)
    }
    fn setup_native_279629d4783b7876(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_279629D4783B7876,
        GROUP_NAME,
        "count_rust_track_d_279629d4783b7876"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_279629d4783b7876)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_279629d4783b7876)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_279629d4783b7876)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_279629d4783b7876)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_279629d4783b7876)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_279629d4783b7876)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_279629d4783b7876)]
    #[bench::zero_run(args = (7usize), setup = setup_native_279629d4783b7876)]
    #[bench::space_run(args = (8usize), setup = setup_native_279629d4783b7876)]
    #[bench::newline_run(args = (9usize), setup = setup_native_279629d4783b7876)]
    #[bench::alternating(args = (10usize), setup = setup_native_279629d4783b7876)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_279629d4783b7876)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_279629d4783b7876)]
    fn native_279629d4783b7876(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_279629d4783b7876"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_279629d4783b7876(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_279629D4783B7876,
        GROUP_NAME,
        "count_rust_track_d_279629d4783b7876"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_279629d4783b7876)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_279629d4783b7876)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_279629d4783b7876)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_279629d4783b7876)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_279629d4783b7876)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_279629d4783b7876)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_279629d4783b7876)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_279629d4783b7876)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_279629d4783b7876)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_279629d4783b7876)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_279629d4783b7876)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_279629d4783b7876)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_279629d4783b7876)]
    fn reference_279629d4783b7876(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_279629d4783b7876"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4e293fa667ac6681(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4E293FA667AC6681,
        GROUP_NAME,
        "count_rust_scan_d_4e293fa667ac6681"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4e293fa667ac6681)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4e293fa667ac6681)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4e293fa667ac6681)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4e293fa667ac6681)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4e293fa667ac6681)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4e293fa667ac6681)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4e293fa667ac6681)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4e293fa667ac6681)]
    #[bench::space_run(args = (8usize), setup = setup_native_4e293fa667ac6681)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4e293fa667ac6681)]
    #[bench::alternating(args = (10usize), setup = setup_native_4e293fa667ac6681)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4e293fa667ac6681)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4e293fa667ac6681)]
    fn native_4e293fa667ac6681(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4e293fa667ac6681"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4e293fa667ac6681(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4E293FA667AC6681,
        GROUP_NAME,
        "count_rust_scan_d_4e293fa667ac6681"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4e293fa667ac6681)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4e293fa667ac6681)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4e293fa667ac6681)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4e293fa667ac6681)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4e293fa667ac6681)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4e293fa667ac6681)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4e293fa667ac6681)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4e293fa667ac6681)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4e293fa667ac6681)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4e293fa667ac6681)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4e293fa667ac6681)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4e293fa667ac6681)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4e293fa667ac6681)]
    fn reference_4e293fa667ac6681(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4e293fa667ac6681"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6917bf00db5db671(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6917BF00DB5DB671,
        GROUP_NAME,
        "count_rust_index_scans_d_6917bf00db5db671"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6917bf00db5db671)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6917bf00db5db671)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6917bf00db5db671)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6917bf00db5db671)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6917bf00db5db671)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6917bf00db5db671)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6917bf00db5db671)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6917bf00db5db671)]
    #[bench::space_run(args = (8usize), setup = setup_native_6917bf00db5db671)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6917bf00db5db671)]
    #[bench::alternating(args = (10usize), setup = setup_native_6917bf00db5db671)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6917bf00db5db671)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6917bf00db5db671)]
    fn native_6917bf00db5db671(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6917bf00db5db671"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6917bf00db5db671(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6917BF00DB5DB671,
        GROUP_NAME,
        "count_rust_index_scans_d_6917bf00db5db671"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6917bf00db5db671)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6917bf00db5db671)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6917bf00db5db671)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6917bf00db5db671)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6917bf00db5db671)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6917bf00db5db671)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6917bf00db5db671)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6917bf00db5db671)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6917bf00db5db671)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6917bf00db5db671)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6917bf00db5db671)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6917bf00db5db671)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6917bf00db5db671)]
    fn reference_6917bf00db5db671(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6917bf00db5db671"
        );
        std::hint::black_box(result)
    }
    fn setup_native_89a711f4e8c87902(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_89A711F4E8C87902, GROUP_NAME, "count_rust_l_d_89a711f4e8c87902")]
    #[bench::empty(args = (0usize), setup = setup_native_89a711f4e8c87902)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_89a711f4e8c87902)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_89a711f4e8c87902)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_89a711f4e8c87902)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_89a711f4e8c87902)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_89a711f4e8c87902)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_89a711f4e8c87902)]
    #[bench::zero_run(args = (7usize), setup = setup_native_89a711f4e8c87902)]
    #[bench::space_run(args = (8usize), setup = setup_native_89a711f4e8c87902)]
    #[bench::newline_run(args = (9usize), setup = setup_native_89a711f4e8c87902)]
    #[bench::alternating(args = (10usize), setup = setup_native_89a711f4e8c87902)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_89a711f4e8c87902)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_89a711f4e8c87902)]
    fn native_89a711f4e8c87902(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_89a711f4e8c87902"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_89a711f4e8c87902(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_89A711F4E8C87902,
        GROUP_NAME,
        "count_rust_l_d_89a711f4e8c87902"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_89a711f4e8c87902)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_89a711f4e8c87902)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_89a711f4e8c87902)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_89a711f4e8c87902)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_89a711f4e8c87902)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_89a711f4e8c87902)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_89a711f4e8c87902)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_89a711f4e8c87902)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_89a711f4e8c87902)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_89a711f4e8c87902)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_89a711f4e8c87902)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_89a711f4e8c87902)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_89a711f4e8c87902)]
    fn reference_89a711f4e8c87902(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_89a711f4e8c87902"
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
                criterion::BenchmarkId::new(NATIVE_773319176AC508D3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_773319176ac508d3(regime);
                    bencher.iter(|| native_773319176ac508d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_773319176AC508D3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_773319176ac508d3(regime);
                    bencher.iter(|| reference_773319176ac508d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2C4EB0734852638B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2c4eb0734852638b(regime);
                    bencher.iter(|| native_2c4eb0734852638b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2C4EB0734852638B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2c4eb0734852638b(regime);
                    bencher.iter(|| reference_2c4eb0734852638b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F532602BCF27760F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f532602bcf27760f(regime);
                    bencher.iter(|| native_f532602bcf27760f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F532602BCF27760F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f532602bcf27760f(regime);
                    bencher.iter(|| reference_f532602bcf27760f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_70FE4DA22C6D1998.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_70fe4da22c6d1998(regime);
                    bencher.iter(|| native_70fe4da22c6d1998(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_70FE4DA22C6D1998.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_70fe4da22c6d1998(regime);
                    bencher.iter(|| reference_70fe4da22c6d1998(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FA5FAD2017917237.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fa5fad2017917237(regime);
                    bencher.iter(|| native_fa5fad2017917237(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FA5FAD2017917237.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fa5fad2017917237(regime);
                    bencher.iter(|| reference_fa5fad2017917237(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_21D631223B8064BA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_21d631223b8064ba(regime);
                    bencher.iter(|| native_21d631223b8064ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_21D631223B8064BA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_21d631223b8064ba(regime);
                    bencher.iter(|| reference_21d631223b8064ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_31B3D80D00604C1E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_31b3d80d00604c1e(regime);
                    bencher.iter(|| native_31b3d80d00604c1e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_31B3D80D00604C1E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_31b3d80d00604c1e(regime);
                    bencher.iter(|| reference_31b3d80d00604c1e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EA15B4D5153DB957.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ea15b4d5153db957(regime);
                    bencher.iter(|| native_ea15b4d5153db957(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EA15B4D5153DB957.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ea15b4d5153db957(regime);
                    bencher.iter(|| reference_ea15b4d5153db957(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DF6D719A53BE796E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_df6d719a53be796e(regime);
                    bencher.iter(|| native_df6d719a53be796e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DF6D719A53BE796E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_df6d719a53be796e(regime);
                    bencher.iter(|| reference_df6d719a53be796e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C96A7EB9765AE756.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c96a7eb9765ae756(regime);
                    bencher.iter(|| native_c96a7eb9765ae756(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C96A7EB9765AE756.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c96a7eb9765ae756(regime);
                    bencher.iter(|| reference_c96a7eb9765ae756(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_650AE9444D0EBCB7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_650ae9444d0ebcb7(regime);
                    bencher.iter(|| native_650ae9444d0ebcb7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_650AE9444D0EBCB7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_650ae9444d0ebcb7(regime);
                    bencher.iter(|| reference_650ae9444d0ebcb7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_56CC8371A29DBB1E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_56cc8371a29dbb1e(regime);
                    bencher.iter(|| native_56cc8371a29dbb1e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_56CC8371A29DBB1E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_56cc8371a29dbb1e(regime);
                    bencher.iter(|| reference_56cc8371a29dbb1e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8F4A955195047E98.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8f4a955195047e98(regime);
                    bencher.iter(|| native_8f4a955195047e98(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8F4A955195047E98.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8f4a955195047e98(regime);
                    bencher.iter(|| reference_8f4a955195047e98(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_39548C58ECA9D4DF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_39548c58eca9d4df(regime);
                    bencher.iter(|| native_39548c58eca9d4df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_39548C58ECA9D4DF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_39548c58eca9d4df(regime);
                    bencher.iter(|| reference_39548c58eca9d4df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D5FEEE521DDAFEE2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d5feee521ddafee2(regime);
                    bencher.iter(|| native_d5feee521ddafee2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D5FEEE521DDAFEE2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d5feee521ddafee2(regime);
                    bencher.iter(|| reference_d5feee521ddafee2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FC12C9C9C4B1F86C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fc12c9c9c4b1f86c(regime);
                    bencher.iter(|| native_fc12c9c9c4b1f86c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FC12C9C9C4B1F86C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fc12c9c9c4b1f86c(regime);
                    bencher.iter(|| reference_fc12c9c9c4b1f86c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EBEBFECE8743B6C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ebebfece8743b6c6(regime);
                    bencher.iter(|| native_ebebfece8743b6c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EBEBFECE8743B6C6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ebebfece8743b6c6(regime);
                    bencher.iter(|| reference_ebebfece8743b6c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0737C5FB363BEC4E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0737c5fb363bec4e(regime);
                    bencher.iter(|| native_0737c5fb363bec4e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0737C5FB363BEC4E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0737c5fb363bec4e(regime);
                    bencher.iter(|| reference_0737c5fb363bec4e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1003446DEFA65EA0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1003446defa65ea0(regime);
                    bencher.iter(|| native_1003446defa65ea0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1003446DEFA65EA0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1003446defa65ea0(regime);
                    bencher.iter(|| reference_1003446defa65ea0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1A29F6C6FD262ADE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1a29f6c6fd262ade(regime);
                    bencher.iter(|| native_1a29f6c6fd262ade(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1A29F6C6FD262ADE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1a29f6c6fd262ade(regime);
                    bencher.iter(|| reference_1a29f6c6fd262ade(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2F80780552404418.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2f80780552404418(regime);
                    bencher.iter(|| native_2f80780552404418(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2F80780552404418.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2f80780552404418(regime);
                    bencher.iter(|| reference_2f80780552404418(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D973565639D2F23F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d973565639d2f23f(regime);
                    bencher.iter(|| native_d973565639d2f23f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D973565639D2F23F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d973565639d2f23f(regime);
                    bencher.iter(|| reference_d973565639d2f23f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0807D416190D0ACA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0807d416190d0aca(regime);
                    bencher.iter(|| native_0807d416190d0aca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0807D416190D0ACA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0807d416190d0aca(regime);
                    bencher.iter(|| reference_0807d416190d0aca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_57B6C1EFDAE73DC0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_57b6c1efdae73dc0(regime);
                    bencher.iter(|| native_57b6c1efdae73dc0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_57B6C1EFDAE73DC0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_57b6c1efdae73dc0(regime);
                    bencher.iter(|| reference_57b6c1efdae73dc0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_00A73984CAD77B0B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_00a73984cad77b0b(regime);
                    bencher.iter(|| native_00a73984cad77b0b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_00A73984CAD77B0B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_00a73984cad77b0b(regime);
                    bencher.iter(|| reference_00a73984cad77b0b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_02D6C29DF7C65015.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_02d6c29df7c65015(regime);
                    bencher.iter(|| native_02d6c29df7c65015(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_02D6C29DF7C65015.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_02d6c29df7c65015(regime);
                    bencher.iter(|| reference_02d6c29df7c65015(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_09939278F5A6861C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_09939278f5a6861c(regime);
                    bencher.iter(|| native_09939278f5a6861c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_09939278F5A6861C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_09939278f5a6861c(regime);
                    bencher.iter(|| reference_09939278f5a6861c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0F7ACEF86C3D5762.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0f7acef86c3d5762(regime);
                    bencher.iter(|| native_0f7acef86c3d5762(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0F7ACEF86C3D5762.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0f7acef86c3d5762(regime);
                    bencher.iter(|| reference_0f7acef86c3d5762(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_279629D4783B7876.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_279629d4783b7876(regime);
                    bencher.iter(|| native_279629d4783b7876(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_279629D4783B7876.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_279629d4783b7876(regime);
                    bencher.iter(|| reference_279629d4783b7876(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4E293FA667AC6681.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4e293fa667ac6681(regime);
                    bencher.iter(|| native_4e293fa667ac6681(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4E293FA667AC6681.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4e293fa667ac6681(regime);
                    bencher.iter(|| reference_4e293fa667ac6681(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6917BF00DB5DB671.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6917bf00db5db671(regime);
                    bencher.iter(|| native_6917bf00db5db671(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6917BF00DB5DB671.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6917bf00db5db671(regime);
                    bencher.iter(|| reference_6917bf00db5db671(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_89A711F4E8C87902.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_89a711f4e8c87902(regime);
                    bencher.iter(|| native_89a711f4e8c87902(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_89A711F4E8C87902.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_89a711f4e8c87902(regime);
                    bencher.iter(|| reference_89a711f4e8c87902(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_773319176AC508D3 , REFERENCE_773319176AC508D3 , NATIVE_2C4EB0734852638B , REFERENCE_2C4EB0734852638B , NATIVE_F532602BCF27760F , REFERENCE_F532602BCF27760F , NATIVE_70FE4DA22C6D1998 , REFERENCE_70FE4DA22C6D1998 , NATIVE_FA5FAD2017917237 , REFERENCE_FA5FAD2017917237 , NATIVE_21D631223B8064BA , REFERENCE_21D631223B8064BA , NATIVE_31B3D80D00604C1E , REFERENCE_31B3D80D00604C1E , NATIVE_EA15B4D5153DB957 , REFERENCE_EA15B4D5153DB957 , NATIVE_DF6D719A53BE796E , REFERENCE_DF6D719A53BE796E , NATIVE_C96A7EB9765AE756 , REFERENCE_C96A7EB9765AE756 , NATIVE_650AE9444D0EBCB7 , REFERENCE_650AE9444D0EBCB7 , NATIVE_56CC8371A29DBB1E , REFERENCE_56CC8371A29DBB1E , NATIVE_8F4A955195047E98 , REFERENCE_8F4A955195047E98 , NATIVE_39548C58ECA9D4DF , REFERENCE_39548C58ECA9D4DF , NATIVE_D5FEEE521DDAFEE2 , REFERENCE_D5FEEE521DDAFEE2 , NATIVE_FC12C9C9C4B1F86C , REFERENCE_FC12C9C9C4B1F86C , NATIVE_EBEBFECE8743B6C6 , REFERENCE_EBEBFECE8743B6C6 , NATIVE_0737C5FB363BEC4E , REFERENCE_0737C5FB363BEC4E , NATIVE_1003446DEFA65EA0 , REFERENCE_1003446DEFA65EA0 , NATIVE_1A29F6C6FD262ADE , REFERENCE_1A29F6C6FD262ADE , NATIVE_2F80780552404418 , REFERENCE_2F80780552404418 , NATIVE_D973565639D2F23F , REFERENCE_D973565639D2F23F , NATIVE_0807D416190D0ACA , REFERENCE_0807D416190D0ACA , NATIVE_57B6C1EFDAE73DC0 , REFERENCE_57B6C1EFDAE73DC0 , NATIVE_00A73984CAD77B0B , REFERENCE_00A73984CAD77B0B , NATIVE_02D6C29DF7C65015 , REFERENCE_02D6C29DF7C65015 , NATIVE_09939278F5A6861C , REFERENCE_09939278F5A6861C , NATIVE_0F7ACEF86C3D5762 , REFERENCE_0F7ACEF86C3D5762 , NATIVE_279629D4783B7876 , REFERENCE_279629D4783B7876 , NATIVE_4E293FA667AC6681 , REFERENCE_4E293FA667AC6681 , NATIVE_6917BF00DB5DB671 , REFERENCE_6917BF00DB5DB671 , NATIVE_89A711F4E8C87902 , REFERENCE_89A711F4E8C87902] , } , } ,);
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
