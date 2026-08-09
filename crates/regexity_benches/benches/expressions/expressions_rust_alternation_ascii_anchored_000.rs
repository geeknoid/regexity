//! Count workloads for related rust expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_rust_alternation_ascii_anchored_000";
regexity::regex!(Native0, "(^|/)@?babel[-/]loader($|/|\\.)", dialect = Rust);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Native1, "(^|/)@?sass[-/]loader($|/|\\.)", dialect = Rust);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Native2, "^((-?[0-9])|--)", dialect = Rust);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Native3, "^(0|[1-9][0-9]*)$", dialect = Rust);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Native4, "^(\\/|[A-Za-z]:\\\\|\\\\\\\\)", dialect = Rust);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Native5,
    "^(\\/|[A-Za-z]:\\\\|\\\\\\\\|\\.\\.?(\\/|$))",
    dialect = Rust
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Native6, "^(//|https?://|#)", dialect = Rust);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Native7, "^(INFO|ERROR)", dialect = Rust);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Native8, "^(default|host)$", dialect = Rust);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Native9, "^(INFO|ERROR) ", dialect = Rust);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Native10,
    "^(webpack://|rspack://)\\[namespace\\]/\\[resourcePath\\]$",
    dialect = Rust
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Native11,
    "^(react|react-dom|react-server-dom-webpack)($|/)",
    dialect = Rust
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Native12,
    "^(connection received|connection authorized|connection authenticated|disconnection)",
    dialect = Rust
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Native13,
    "^(use |import |from |require\\(|#include)",
    dialect = Rust
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Native14,
    "^(await|break|case|catch|class|const|continue|debugger|default|delete|do|else|enum|export|extends|false|finally|for|function|if|implements|import|in|instanceof|interface|let|new|null|package|private|protected|public|return|super|switch|static|this|throw|try|true|typeof|var|void|while|with|yield)$",
    dialect = Rust
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Native15, "^(fg:|bg:)?(0|[1-9][0-9]{0,2})$", dialect = Rust);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Native16, "^(fg:|bg:)?#([[:xdigit:]]{3})$", dialect = Rust);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Native17, "^(fg:|bg:)?#([[:xdigit:]]{6})$", dialect = Rust);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Native18,
    "^macosx-(x86_64|arm64)(_minimal_xcode)?$",
    dialect = Rust
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Native19,
    "^\\[info\\] (welcome to sbt|loading |set current project|Updating |Resolved |Fetching |downloading |Done )",
    dialect = Rust
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Native20, "^readme([.](md|txt))?$", dialect = Rust);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Native21, "^\\.\\.?(\\/|$)", dialect = Rust);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Native22, "^[A-Za-z]:[/\\\\]|^\\\\\\\\", dialect = Rust);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Native23,
    "^(?:\\.\\./|\\./|[a-zA-Z0-9_-]+)/?$",
    dialect = Rust
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Native24, "^(?:track|browser|#)", dialect = Rust);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Native25,
    "(?mi)^-- ApplicationIntent=ReadOnly *(?:\\r|\\n|$)",
    dialect = Rust
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Native26,
    "(?i)\\b(part|chapter|vol|volume)\\b",
    dialect = Rust
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Native27, "\\b(hmm|mm|mhm|mmm|uh|um)\\b", dialect = Rust);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Native28,
    "\\b(proxy_pass|proxy_redirect|proxy_set_header|proxy_http_version|fastcgi_pass|grpc_pass|uwsgi_pass)\\b",
    dialect = Rust
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Native29,
    "\\bZXlK(?:(?P<alg>aGJHY2lPaU)|(?P<apu>aGNIVWlPaU)|(?P<apv>aGNIWWlPaU)|(?P<aud>aGRXUWlPaU)|(?P<b64>aU5qUWlP)|(?P<crit>amNtbDBJanBi)|(?P<cty>amRIa2lPaU)|(?P<epk>bGNHc2lPbn)|(?P<enc>bGJtTWlPaU)|(?P<jku>cWEzVWlPaU)|(?P<jwk>cWQyc2lPb)|(?P<iss>cGMzTWlPaU)|(?P<iv>cGRpSTZJ)|(?P<kid>cmFXUWlP)|(?P<key_ops>clpYbGZiM0J6SWpwY)|(?P<kty>cmRIa2lPaUp)|(?P<nonce>dWIyNWpaU0k2)|(?P<p2c>d01tTWlP)|(?P<p2s>d01uTWlPaU)|(?P<ppt>d2NIUWlPaU)|(?P<sub>emRXSWlPaU)|(?P<svt>emRuUWlP)|(?P<tag>MFlXY2lPaU)|(?P<typ>MGVYQWlPaUp)|(?P<url>MWNtd2l)|(?P<use>MWMyVWlPaUp)|(?P<ver>MlpYSWlPaU)|(?P<version>MlpYSnphVzl1SWpv)|(?P<x>NElqb2)|(?P<x5c>NE5XTWlP)|(?P<x5t>NE5YUWlPaU)|(?P<x5ts256>NE5YUWpVekkxTmlJNkl)|(?P<x5u>NE5YVWlPaU)|(?P<zip>NmFYQWlPaU))[a-zA-Z0-9\\/\\\\_+\\-\\r\\n]{40,}={0,2}",
    dialect = Rust
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Native30,
    "\\.(css|less|sass|scss|styl|stylus|pcss|postcss|sss)(?:$|\\?)$",
    dialect = Rust
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Native31,
    "(?i)(?:\\b|_)loong(?:arch)?_?64(?:\\b|_)",
    dialect = Rust
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 14177usize,
        id: "41ce39d0c6c2226f",
        pattern: "(^|/)@?babel[-/]loader($|/|\\.)",
        engine: "Rust regex",
        url: "https://github.com/vercel/next.js/blob/7421a868ad7eb878efcaa27cbc280b39e72ed757/crates/next-core/src/next_shared/webpack_rules/babel.rs#L44",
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
        index: 14055usize,
        id: "5fd50c0a31503851",
        pattern: "(^|/)@?sass[-/]loader($|/|\\.)",
        engine: "Rust regex",
        url: "https://github.com/vercel/next.js/blob/7421a868ad7eb878efcaa27cbc280b39e72ed757/crates/next-core/src/next_shared/webpack_rules/sass.rs#L23",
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
        index: 8758usize,
        id: "141f7addfa691ec7",
        pattern: "^((-?[0-9])|--)",
        engine: "Rust regex",
        url: "https://github.com/web-infra-dev/rspack/blob/19f07b50cccabb05ec3eae47c79fb4d0a6889d11/crates/rspack_plugin_css/src/utils.rs#L31",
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
        index: 8974usize,
        id: "12d8214f6384e42f",
        pattern: "^(0|[1-9][0-9]*)$",
        engine: "Rust regex",
        url: "https://github.com/casey/just/blob/b20386abdbae867a49cdff6c3c0f2b547faa9b23/src/attribute.rs#L304",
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
        index: 9905usize,
        id: "05c4b62463818df7",
        pattern: "^(\\/|[A-Za-z]:\\\\|\\\\\\\\)",
        engine: "Rust regex",
        url: "https://github.com/web-infra-dev/rspack/blob/19f07b50cccabb05ec3eae47c79fb4d0a6889d11/crates/rspack_plugin_mf/src/sharing/consume_shared_plugin.rs#L69",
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
        index: 9906usize,
        id: "dc879f19e3f852b0",
        pattern: "^(\\/|[A-Za-z]:\\\\|\\\\\\\\|\\.\\.?(\\/|$))",
        engine: "Rust regex",
        url: "https://github.com/web-infra-dev/rspack/blob/19f07b50cccabb05ec3eae47c79fb4d0a6889d11/crates/rspack_plugin_mf/src/sharing/provide_shared_plugin.rs#L26",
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
        index: 8965usize,
        id: "08e07f39b8519ab5",
        pattern: "^(//|https?://|#)",
        engine: "Rust regex",
        url: "https://github.com/web-infra-dev/rspack/blob/19f07b50cccabb05ec3eae47c79fb4d0a6889d11/crates/rspack_plugin_schemes/src/http_uri/mod.rs#L21",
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
        index: 14266usize,
        id: "e69f4efa085fa6ac",
        pattern: "^(INFO|ERROR)",
        engine: "Rust regex",
        url: "https://github.com/vectordotdev/vector/blob/1f7f0a70af1a3562625a95bc441545fa2dd4eef8/src/line_agg.rs#L735",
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
        index: 10129usize,
        id: "9c8f65a94d50431f",
        pattern: "^(default|host)$",
        engine: "Rust regex",
        url: "https://github.com/facebook/buck2/blob/6200659522f23add84a9cd842e6689ba7556caca/app/buck2_core/src/provider/flavors.rs#L30",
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
        index: 14261usize,
        id: "4059bedc3a87ffe4",
        pattern: "^(INFO|ERROR) ",
        engine: "Rust regex",
        url: "https://github.com/vectordotdev/vector/blob/1f7f0a70af1a3562625a95bc441545fa2dd4eef8/src/line_agg.rs#L510",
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
        index: 10284usize,
        id: "948afaf8ba6e12be",
        pattern: "^(webpack://|rspack://)\\[namespace\\]/\\[resourcePath\\]$",
        engine: "Rust regex",
        url: "https://github.com/web-infra-dev/rspack/blob/19f07b50cccabb05ec3eae47c79fb4d0a6889d11/crates/rspack_plugin_devtool/src/module_filename_helpers.rs#L41",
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
        index: 14394usize,
        id: "8f429438069a142b",
        pattern: "^(react|react-dom|react-server-dom-webpack)($|/)",
        engine: "Rust regex",
        url: "https://github.com/Aloys7878/ROYAL-MIX-/blob/1ab0ab6779e24a00996644e7d4ed5484e6a0dbc8/rspack/crates/binding/src/handle_externals.rs#L31",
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
        index: 14233usize,
        id: "efd689bf606cc14d",
        pattern: "^(connection received|connection authorized|connection authenticated|disconnection)",
        engine: "Rust regex",
        url: "https://github.com/PostHog/posthog/blob/bb9b07e671770c3fca26b2f1cc52a7a9000be94d/rust/pgcollector/src/logs/parse.rs#L266",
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
        index: 14254usize,
        id: "fa68a0c47e27a454",
        pattern: "^(use |import |from |require\\(|#include)",
        engine: "Rust regex",
        url: "https://github.com/rtk-ai/rtk/blob/a93d63b9b99fbbdded5ce22cb83b9bc032b5b2a5/src/core/filter.rs#L233",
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
        index: 10112usize,
        id: "a870efd0e4ea75c6",
        pattern: "^(await|break|case|catch|class|const|continue|debugger|default|delete|do|else|enum|export|extends|false|finally|for|function|if|implements|import|in|instanceof|interface|let|new|null|package|private|protected|public|return|super|switch|static|this|throw|try|true|typeof|var|void|while|with|yield)$",
        engine: "Rust regex",
        url: "https://github.com/web-infra-dev/rspack/blob/19f07b50cccabb05ec3eae47c79fb4d0a6889d11/crates/rspack_plugin_library/src/assign_library_plugin.rs#L589",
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
        index: 10142usize,
        id: "a4f3849e4b204d3d",
        pattern: "^(fg:|bg:)?(0|[1-9][0-9]{0,2})$",
        engine: "Rust regex",
        url: "https://github.com/casey/just/blob/b20386abdbae867a49cdff6c3c0f2b547faa9b23/src/function.rs#L734",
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
        index: 10140usize,
        id: "7783bfb3cef648ff",
        pattern: "^(fg:|bg:)?#([[:xdigit:]]{3})$",
        engine: "Rust regex",
        url: "https://github.com/casey/just/blob/b20386abdbae867a49cdff6c3c0f2b547faa9b23/src/function.rs#L740",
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
        index: 10141usize,
        id: "83769dcbc873c026",
        pattern: "^(fg:|bg:)?#([[:xdigit:]]{6})$",
        engine: "Rust regex",
        url: "https://github.com/casey/just/blob/b20386abdbae867a49cdff6c3c0f2b547faa9b23/src/function.rs#L737",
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
        index: 12708usize,
        id: "16ee740d6dfffb2f",
        pattern: "^macosx-(x86_64|arm64)(_minimal_xcode)?$",
        engine: "Rust regex",
        url: "https://github.com/facebook/buck2/blob/6200659522f23add84a9cd842e6689ba7556caca/app/buck2_core/src/provider/flavors.rs#L28",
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
        index: 14211usize,
        id: "a597440d06faae9a",
        pattern: "^\\[info\\] (welcome to sbt|loading |set current project|Updating |Resolved |Fetching |downloading |Done )",
        engine: "Rust regex",
        url: "https://github.com/rtk-ai/rtk/blob/a93d63b9b99fbbdded5ce22cb83b9bc032b5b2a5/src/cmds/scala/sbt_cmd.rs#L47",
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
        index: 12816usize,
        id: "1bf97e641ba28885",
        pattern: "^readme([.](md|txt))?$",
        engine: "Rust regex",
        url: "https://github.com/svenstaro/miniserve/blob/dcc920479accd7d0ec1171a5193464184d3531fc/src/listing.rs#L260",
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
        index: 11787usize,
        id: "7f3c80cdd744d506",
        pattern: "^\\.\\.?(\\/|$)",
        engine: "Rust regex",
        url: "https://github.com/web-infra-dev/rspack/blob/19f07b50cccabb05ec3eae47c79fb4d0a6889d11/crates/rspack_plugin_mf/src/sharing/consume_shared_plugin.rs#L67",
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
        index: 14247usize,
        id: "3a5d41d197efcc4c",
        pattern: "^[A-Za-z]:[/\\\\]|^\\\\\\\\",
        engine: "Rust regex",
        url: "https://github.com/vercel/next.js/blob/7421a868ad7eb878efcaa27cbc280b39e72ed757/turbopack/crates/turbopack-core/src/resolve/parse.rs#L94",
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
        index: 9171usize,
        id: "425710167675e11a",
        pattern: "^(?:\\.\\./|\\./|[a-zA-Z0-9_-]+)/?$",
        engine: "Rust regex",
        url: "https://github.com/biomejs/biome/blob/e2fc03669886732ac9c768aa00f3ffae46241848/crates/biome_js_analyze/src/lint/security/no_secrets.rs#L363",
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
        index: 9316usize,
        id: "6dce7377f8edfd6b",
        pattern: "^(?:track|browser|#)",
        engine: "Rust regex",
        url: "https://github.com/medialab/xan/blob/60a89e5e2644400dec0f227f0d75ef3962ef92ed/src/config.rs#L89",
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
        index: 14679usize,
        id: "4e482badd9f6aeb8",
        pattern: "(?mi)^-- ApplicationIntent=ReadOnly *(?:\\r|\\n|$)",
        engine: "Rust regex",
        url: "https://github.com/kma-core/windmill/blob/3c2cef6f4c3f140bc81b8fd714026f3711297a47/backend/windmill-worker/src/mssql_executor.rs#L61",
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
        index: 14500usize,
        id: "53c79253389ac2d6",
        pattern: "(?i)\\b(part|chapter|vol|volume)\\b",
        engine: "Rust regex",
        url: "https://github.com/harborstremio/harbor/blob/0117755855d3f43960bad3f9f62b69ef851d5991/harbor-core/src/trust.rs#L103",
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
        index: 14764usize,
        id: "a499f18c5604301e",
        pattern: "\\b(hmm|mm|mhm|mmm|uh|um)\\b",
        engine: "Rust regex",
        url: "https://github.com/akmathur1/Kiku-/blob/cd500ae0f50757d97935d37cc0a43f12261dffc6/src/normalize.rs#L712",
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
        index: 14891usize,
        id: "6ca43a548d2d1ad4",
        pattern: "\\b(proxy_pass|proxy_redirect|proxy_set_header|proxy_http_version|fastcgi_pass|grpc_pass|uwsgi_pass)\\b",
        engine: "Rust regex",
        url: "https://github.com/nitra/7n-rules/blob/40af57694a1eba7dde1dd324e48cebd4a0aade45/crates/rules-core/src/concerns/nginx_default_tpl_template.rs#L160",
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
        index: 7818usize,
        id: "2f3036891dc23778",
        pattern: "\\bZXlK(?:(?P<alg>aGJHY2lPaU)|(?P<apu>aGNIVWlPaU)|(?P<apv>aGNIWWlPaU)|(?P<aud>aGRXUWlPaU)|(?P<b64>aU5qUWlP)|(?P<crit>amNtbDBJanBi)|(?P<cty>amRIa2lPaU)|(?P<epk>bGNHc2lPbn)|(?P<enc>bGJtTWlPaU)|(?P<jku>cWEzVWlPaU)|(?P<jwk>cWQyc2lPb)|(?P<iss>cGMzTWlPaU)|(?P<iv>cGRpSTZJ)|(?P<kid>cmFXUWlP)|(?P<key_ops>clpYbGZiM0J6SWpwY)|(?P<kty>cmRIa2lPaUp)|(?P<nonce>dWIyNWpaU0k2)|(?P<p2c>d01tTWlP)|(?P<p2s>d01uTWlPaU)|(?P<ppt>d2NIUWlPaU)|(?P<sub>emRXSWlPaU)|(?P<svt>emRuUWlP)|(?P<tag>MFlXY2lPaU)|(?P<typ>MGVYQWlPaUp)|(?P<url>MWNtd2l)|(?P<use>MWMyVWlPaUp)|(?P<ver>MlpYSWlPaU)|(?P<version>MlpYSnphVzl1SWpv)|(?P<x>NElqb2)|(?P<x5c>NE5XTWlP)|(?P<x5t>NE5YUWlPaU)|(?P<x5ts256>NE5YUWpVekkxTmlJNkl)|(?P<x5u>NE5YVWlPaU)|(?P<zip>NmFYQWlPaU))[a-zA-Z0-9\\/\\\\_+\\-\\r\\n]{40,}={0,2}",
        engine: "Rust regex",
        url: "https://github.com/biomejs/biome/blob/e2fc03669886732ac9c768aa00f3ffae46241848/crates/biome_js_analyze/src/lint/security/no_secrets.rs#L199",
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
        index: 6641usize,
        id: "eca502ec5c851cdc",
        pattern: "\\.(css|less|sass|scss|styl|stylus|pcss|postcss|sss)(?:$|\\?)$",
        engine: "Rust regex",
        url: "https://github.com/web-infra-dev/rspack/blob/19f07b50cccabb05ec3eae47c79fb4d0a6889d11/crates/rspack_plugin_rsc/src/constants.rs#L20",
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
        index: 1444usize,
        id: "d0e3592592ae02d0",
        pattern: "(?i)(?:\\b|_)loong(?:arch)?_?64(?:\\b|_)",
        engine: "Rust regex",
        url: "https://github.com/jdx/mise/blob/1b78447a2850cd245dcf1636ebd699fc09cdc989/src/backend/asset_matcher.rs#L168",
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
    fn setup_native_41ce39d0c6c2226f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_41CE39D0C6C2226F,
        GROUP_NAME,
        "count_rust_babel_loader_41ce39d0c6c2226f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_41ce39d0c6c2226f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_41ce39d0c6c2226f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_41ce39d0c6c2226f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_41ce39d0c6c2226f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_41ce39d0c6c2226f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_41ce39d0c6c2226f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_41ce39d0c6c2226f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_41ce39d0c6c2226f)]
    #[bench::space_run(args = (8usize), setup = setup_native_41ce39d0c6c2226f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_41ce39d0c6c2226f)]
    #[bench::alternating(args = (10usize), setup = setup_native_41ce39d0c6c2226f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_41ce39d0c6c2226f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_41ce39d0c6c2226f)]
    fn native_41ce39d0c6c2226f(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_41ce39d0c6c2226f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_41ce39d0c6c2226f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_41CE39D0C6C2226F,
        GROUP_NAME,
        "count_rust_babel_loader_41ce39d0c6c2226f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_41ce39d0c6c2226f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_41ce39d0c6c2226f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_41ce39d0c6c2226f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_41ce39d0c6c2226f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_41ce39d0c6c2226f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_41ce39d0c6c2226f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_41ce39d0c6c2226f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_41ce39d0c6c2226f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_41ce39d0c6c2226f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_41ce39d0c6c2226f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_41ce39d0c6c2226f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_41ce39d0c6c2226f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_41ce39d0c6c2226f)]
    fn reference_41ce39d0c6c2226f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_41ce39d0c6c2226f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5fd50c0a31503851(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5FD50C0A31503851,
        GROUP_NAME,
        "count_rust_sass_loader_5fd50c0a31503851"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5fd50c0a31503851)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5fd50c0a31503851)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5fd50c0a31503851)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5fd50c0a31503851)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5fd50c0a31503851)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5fd50c0a31503851)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5fd50c0a31503851)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5fd50c0a31503851)]
    #[bench::space_run(args = (8usize), setup = setup_native_5fd50c0a31503851)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5fd50c0a31503851)]
    #[bench::alternating(args = (10usize), setup = setup_native_5fd50c0a31503851)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5fd50c0a31503851)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5fd50c0a31503851)]
    fn native_5fd50c0a31503851(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5fd50c0a31503851"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5fd50c0a31503851(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5FD50C0A31503851,
        GROUP_NAME,
        "count_rust_sass_loader_5fd50c0a31503851"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5fd50c0a31503851)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5fd50c0a31503851)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5fd50c0a31503851)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5fd50c0a31503851)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5fd50c0a31503851)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5fd50c0a31503851)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5fd50c0a31503851)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5fd50c0a31503851)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5fd50c0a31503851)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5fd50c0a31503851)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5fd50c0a31503851)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5fd50c0a31503851)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5fd50c0a31503851)]
    fn reference_5fd50c0a31503851(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5fd50c0a31503851"
        );
        std::hint::black_box(result)
    }
    fn setup_native_141f7addfa691ec7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_141F7ADDFA691EC7, GROUP_NAME, "count_rust_0_9_141f7addfa691ec7")]
    #[bench::empty(args = (0usize), setup = setup_native_141f7addfa691ec7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_141f7addfa691ec7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_141f7addfa691ec7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_141f7addfa691ec7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_141f7addfa691ec7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_141f7addfa691ec7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_141f7addfa691ec7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_141f7addfa691ec7)]
    #[bench::space_run(args = (8usize), setup = setup_native_141f7addfa691ec7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_141f7addfa691ec7)]
    #[bench::alternating(args = (10usize), setup = setup_native_141f7addfa691ec7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_141f7addfa691ec7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_141f7addfa691ec7)]
    fn native_141f7addfa691ec7(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_141f7addfa691ec7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_141f7addfa691ec7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_141F7ADDFA691EC7,
        GROUP_NAME,
        "count_rust_0_9_141f7addfa691ec7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_141f7addfa691ec7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_141f7addfa691ec7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_141f7addfa691ec7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_141f7addfa691ec7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_141f7addfa691ec7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_141f7addfa691ec7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_141f7addfa691ec7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_141f7addfa691ec7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_141f7addfa691ec7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_141f7addfa691ec7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_141f7addfa691ec7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_141f7addfa691ec7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_141f7addfa691ec7)]
    fn reference_141f7addfa691ec7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_141f7addfa691ec7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_12d8214f6384e42f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_12D8214F6384E42F,
        GROUP_NAME,
        "count_rust_0_1_9_0_12d8214f6384e42f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_12d8214f6384e42f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_12d8214f6384e42f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_12d8214f6384e42f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_12d8214f6384e42f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_12d8214f6384e42f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_12d8214f6384e42f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_12d8214f6384e42f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_12d8214f6384e42f)]
    #[bench::space_run(args = (8usize), setup = setup_native_12d8214f6384e42f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_12d8214f6384e42f)]
    #[bench::alternating(args = (10usize), setup = setup_native_12d8214f6384e42f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_12d8214f6384e42f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_12d8214f6384e42f)]
    fn native_12d8214f6384e42f(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_12d8214f6384e42f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_12d8214f6384e42f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_12D8214F6384E42F,
        GROUP_NAME,
        "count_rust_0_1_9_0_12d8214f6384e42f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_12d8214f6384e42f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_12d8214f6384e42f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_12d8214f6384e42f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_12d8214f6384e42f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_12d8214f6384e42f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_12d8214f6384e42f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_12d8214f6384e42f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_12d8214f6384e42f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_12d8214f6384e42f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_12d8214f6384e42f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_12d8214f6384e42f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_12d8214f6384e42f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_12d8214f6384e42f)]
    fn reference_12d8214f6384e42f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_12d8214f6384e42f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_05c4b62463818df7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_05C4B62463818DF7,
        GROUP_NAME,
        "count_rust_a_za_z_05c4b62463818df7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_05c4b62463818df7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_05c4b62463818df7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_05c4b62463818df7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_05c4b62463818df7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_05c4b62463818df7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_05c4b62463818df7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_05c4b62463818df7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_05c4b62463818df7)]
    #[bench::space_run(args = (8usize), setup = setup_native_05c4b62463818df7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_05c4b62463818df7)]
    #[bench::alternating(args = (10usize), setup = setup_native_05c4b62463818df7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_05c4b62463818df7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_05c4b62463818df7)]
    fn native_05c4b62463818df7(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_05c4b62463818df7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_05c4b62463818df7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_05C4B62463818DF7,
        GROUP_NAME,
        "count_rust_a_za_z_05c4b62463818df7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_05c4b62463818df7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_05c4b62463818df7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_05c4b62463818df7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_05c4b62463818df7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_05c4b62463818df7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_05c4b62463818df7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_05c4b62463818df7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_05c4b62463818df7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_05c4b62463818df7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_05c4b62463818df7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_05c4b62463818df7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_05c4b62463818df7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_05c4b62463818df7)]
    fn reference_05c4b62463818df7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_05c4b62463818df7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dc879f19e3f852b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DC879F19E3F852B0,
        GROUP_NAME,
        "count_rust_a_za_z_dc879f19e3f852b0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dc879f19e3f852b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dc879f19e3f852b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dc879f19e3f852b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dc879f19e3f852b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dc879f19e3f852b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dc879f19e3f852b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dc879f19e3f852b0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dc879f19e3f852b0)]
    #[bench::space_run(args = (8usize), setup = setup_native_dc879f19e3f852b0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dc879f19e3f852b0)]
    #[bench::alternating(args = (10usize), setup = setup_native_dc879f19e3f852b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dc879f19e3f852b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dc879f19e3f852b0)]
    fn native_dc879f19e3f852b0(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dc879f19e3f852b0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dc879f19e3f852b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DC879F19E3F852B0,
        GROUP_NAME,
        "count_rust_a_za_z_dc879f19e3f852b0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dc879f19e3f852b0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dc879f19e3f852b0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dc879f19e3f852b0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dc879f19e3f852b0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dc879f19e3f852b0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dc879f19e3f852b0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dc879f19e3f852b0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dc879f19e3f852b0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dc879f19e3f852b0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dc879f19e3f852b0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dc879f19e3f852b0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dc879f19e3f852b0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dc879f19e3f852b0)]
    fn reference_dc879f19e3f852b0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dc879f19e3f852b0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_08e07f39b8519ab5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_08E07F39B8519AB5,
        GROUP_NAME,
        "count_rust_https_08e07f39b8519ab5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_08e07f39b8519ab5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_08e07f39b8519ab5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_08e07f39b8519ab5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_08e07f39b8519ab5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_08e07f39b8519ab5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_08e07f39b8519ab5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_08e07f39b8519ab5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_08e07f39b8519ab5)]
    #[bench::space_run(args = (8usize), setup = setup_native_08e07f39b8519ab5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_08e07f39b8519ab5)]
    #[bench::alternating(args = (10usize), setup = setup_native_08e07f39b8519ab5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_08e07f39b8519ab5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_08e07f39b8519ab5)]
    fn native_08e07f39b8519ab5(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_08e07f39b8519ab5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_08e07f39b8519ab5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_08E07F39B8519AB5,
        GROUP_NAME,
        "count_rust_https_08e07f39b8519ab5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_08e07f39b8519ab5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_08e07f39b8519ab5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_08e07f39b8519ab5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_08e07f39b8519ab5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_08e07f39b8519ab5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_08e07f39b8519ab5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_08e07f39b8519ab5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_08e07f39b8519ab5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_08e07f39b8519ab5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_08e07f39b8519ab5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_08e07f39b8519ab5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_08e07f39b8519ab5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_08e07f39b8519ab5)]
    fn reference_08e07f39b8519ab5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_08e07f39b8519ab5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e69f4efa085fa6ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E69F4EFA085FA6AC,
        GROUP_NAME,
        "count_rust_info_error_e69f4efa085fa6ac"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e69f4efa085fa6ac)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e69f4efa085fa6ac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e69f4efa085fa6ac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e69f4efa085fa6ac)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e69f4efa085fa6ac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e69f4efa085fa6ac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e69f4efa085fa6ac)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e69f4efa085fa6ac)]
    #[bench::space_run(args = (8usize), setup = setup_native_e69f4efa085fa6ac)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e69f4efa085fa6ac)]
    #[bench::alternating(args = (10usize), setup = setup_native_e69f4efa085fa6ac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e69f4efa085fa6ac)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e69f4efa085fa6ac)]
    fn native_e69f4efa085fa6ac(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e69f4efa085fa6ac"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e69f4efa085fa6ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E69F4EFA085FA6AC,
        GROUP_NAME,
        "count_rust_info_error_e69f4efa085fa6ac"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e69f4efa085fa6ac)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e69f4efa085fa6ac)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e69f4efa085fa6ac)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e69f4efa085fa6ac)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e69f4efa085fa6ac)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e69f4efa085fa6ac)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e69f4efa085fa6ac)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e69f4efa085fa6ac)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e69f4efa085fa6ac)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e69f4efa085fa6ac)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e69f4efa085fa6ac)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e69f4efa085fa6ac)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e69f4efa085fa6ac)]
    fn reference_e69f4efa085fa6ac(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e69f4efa085fa6ac"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9c8f65a94d50431f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9C8F65A94D50431F,
        GROUP_NAME,
        "count_rust_default_host_9c8f65a94d50431f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9c8f65a94d50431f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9c8f65a94d50431f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9c8f65a94d50431f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9c8f65a94d50431f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9c8f65a94d50431f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9c8f65a94d50431f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9c8f65a94d50431f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9c8f65a94d50431f)]
    #[bench::space_run(args = (8usize), setup = setup_native_9c8f65a94d50431f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9c8f65a94d50431f)]
    #[bench::alternating(args = (10usize), setup = setup_native_9c8f65a94d50431f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9c8f65a94d50431f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9c8f65a94d50431f)]
    fn native_9c8f65a94d50431f(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9c8f65a94d50431f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9c8f65a94d50431f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9C8F65A94D50431F,
        GROUP_NAME,
        "count_rust_default_host_9c8f65a94d50431f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9c8f65a94d50431f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9c8f65a94d50431f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9c8f65a94d50431f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9c8f65a94d50431f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9c8f65a94d50431f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9c8f65a94d50431f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9c8f65a94d50431f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9c8f65a94d50431f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9c8f65a94d50431f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9c8f65a94d50431f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9c8f65a94d50431f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9c8f65a94d50431f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9c8f65a94d50431f)]
    fn reference_9c8f65a94d50431f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9c8f65a94d50431f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4059bedc3a87ffe4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4059BEDC3A87FFE4,
        GROUP_NAME,
        "count_rust_info_error_4059bedc3a87ffe4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4059bedc3a87ffe4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4059bedc3a87ffe4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4059bedc3a87ffe4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4059bedc3a87ffe4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4059bedc3a87ffe4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4059bedc3a87ffe4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4059bedc3a87ffe4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4059bedc3a87ffe4)]
    #[bench::space_run(args = (8usize), setup = setup_native_4059bedc3a87ffe4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4059bedc3a87ffe4)]
    #[bench::alternating(args = (10usize), setup = setup_native_4059bedc3a87ffe4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4059bedc3a87ffe4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4059bedc3a87ffe4)]
    fn native_4059bedc3a87ffe4(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4059bedc3a87ffe4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4059bedc3a87ffe4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4059BEDC3A87FFE4,
        GROUP_NAME,
        "count_rust_info_error_4059bedc3a87ffe4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4059bedc3a87ffe4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4059bedc3a87ffe4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4059bedc3a87ffe4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4059bedc3a87ffe4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4059bedc3a87ffe4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4059bedc3a87ffe4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4059bedc3a87ffe4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4059bedc3a87ffe4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4059bedc3a87ffe4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4059bedc3a87ffe4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4059bedc3a87ffe4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4059bedc3a87ffe4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4059bedc3a87ffe4)]
    fn reference_4059bedc3a87ffe4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4059bedc3a87ffe4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_948afaf8ba6e12be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_948AFAF8BA6E12BE,
        GROUP_NAME,
        "count_rust_webpack_rspack_namespace_res_948afaf8ba6e12be"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_948afaf8ba6e12be)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_948afaf8ba6e12be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_948afaf8ba6e12be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_948afaf8ba6e12be)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_948afaf8ba6e12be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_948afaf8ba6e12be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_948afaf8ba6e12be)]
    #[bench::zero_run(args = (7usize), setup = setup_native_948afaf8ba6e12be)]
    #[bench::space_run(args = (8usize), setup = setup_native_948afaf8ba6e12be)]
    #[bench::newline_run(args = (9usize), setup = setup_native_948afaf8ba6e12be)]
    #[bench::alternating(args = (10usize), setup = setup_native_948afaf8ba6e12be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_948afaf8ba6e12be)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_948afaf8ba6e12be)]
    fn native_948afaf8ba6e12be(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_948afaf8ba6e12be"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_948afaf8ba6e12be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_948AFAF8BA6E12BE,
        GROUP_NAME,
        "count_rust_webpack_rspack_namespace_res_948afaf8ba6e12be"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_948afaf8ba6e12be)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_948afaf8ba6e12be)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_948afaf8ba6e12be)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_948afaf8ba6e12be)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_948afaf8ba6e12be)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_948afaf8ba6e12be)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_948afaf8ba6e12be)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_948afaf8ba6e12be)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_948afaf8ba6e12be)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_948afaf8ba6e12be)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_948afaf8ba6e12be)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_948afaf8ba6e12be)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_948afaf8ba6e12be)]
    fn reference_948afaf8ba6e12be(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_948afaf8ba6e12be"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8f429438069a142b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8F429438069A142B,
        GROUP_NAME,
        "count_rust_react_react_dom_react_8f429438069a142b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8f429438069a142b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8f429438069a142b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8f429438069a142b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8f429438069a142b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8f429438069a142b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8f429438069a142b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8f429438069a142b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8f429438069a142b)]
    #[bench::space_run(args = (8usize), setup = setup_native_8f429438069a142b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8f429438069a142b)]
    #[bench::alternating(args = (10usize), setup = setup_native_8f429438069a142b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8f429438069a142b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8f429438069a142b)]
    fn native_8f429438069a142b(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8f429438069a142b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8f429438069a142b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8F429438069A142B,
        GROUP_NAME,
        "count_rust_react_react_dom_react_8f429438069a142b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8f429438069a142b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8f429438069a142b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8f429438069a142b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8f429438069a142b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8f429438069a142b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8f429438069a142b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8f429438069a142b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8f429438069a142b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8f429438069a142b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8f429438069a142b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8f429438069a142b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8f429438069a142b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8f429438069a142b)]
    fn reference_8f429438069a142b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8f429438069a142b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_efd689bf606cc14d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EFD689BF606CC14D,
        GROUP_NAME,
        "count_rust_connection_received_connecti_efd689bf606cc14d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_efd689bf606cc14d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_efd689bf606cc14d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_efd689bf606cc14d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_efd689bf606cc14d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_efd689bf606cc14d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_efd689bf606cc14d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_efd689bf606cc14d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_efd689bf606cc14d)]
    #[bench::space_run(args = (8usize), setup = setup_native_efd689bf606cc14d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_efd689bf606cc14d)]
    #[bench::alternating(args = (10usize), setup = setup_native_efd689bf606cc14d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_efd689bf606cc14d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_efd689bf606cc14d)]
    fn native_efd689bf606cc14d(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_efd689bf606cc14d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_efd689bf606cc14d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EFD689BF606CC14D,
        GROUP_NAME,
        "count_rust_connection_received_connecti_efd689bf606cc14d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_efd689bf606cc14d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_efd689bf606cc14d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_efd689bf606cc14d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_efd689bf606cc14d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_efd689bf606cc14d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_efd689bf606cc14d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_efd689bf606cc14d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_efd689bf606cc14d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_efd689bf606cc14d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_efd689bf606cc14d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_efd689bf606cc14d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_efd689bf606cc14d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_efd689bf606cc14d)]
    fn reference_efd689bf606cc14d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_efd689bf606cc14d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fa68a0c47e27a454(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FA68A0C47E27A454,
        GROUP_NAME,
        "count_rust_use_import_from_require_fa68a0c47e27a454"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fa68a0c47e27a454)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fa68a0c47e27a454)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fa68a0c47e27a454)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fa68a0c47e27a454)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fa68a0c47e27a454)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fa68a0c47e27a454)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fa68a0c47e27a454)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fa68a0c47e27a454)]
    #[bench::space_run(args = (8usize), setup = setup_native_fa68a0c47e27a454)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fa68a0c47e27a454)]
    #[bench::alternating(args = (10usize), setup = setup_native_fa68a0c47e27a454)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fa68a0c47e27a454)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fa68a0c47e27a454)]
    fn native_fa68a0c47e27a454(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fa68a0c47e27a454"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fa68a0c47e27a454(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FA68A0C47E27A454,
        GROUP_NAME,
        "count_rust_use_import_from_require_fa68a0c47e27a454"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fa68a0c47e27a454)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fa68a0c47e27a454)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fa68a0c47e27a454)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fa68a0c47e27a454)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fa68a0c47e27a454)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fa68a0c47e27a454)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fa68a0c47e27a454)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fa68a0c47e27a454)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fa68a0c47e27a454)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fa68a0c47e27a454)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fa68a0c47e27a454)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fa68a0c47e27a454)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fa68a0c47e27a454)]
    fn reference_fa68a0c47e27a454(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fa68a0c47e27a454"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a870efd0e4ea75c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A870EFD0E4EA75C6,
        GROUP_NAME,
        "count_rust_await_break_case_catch_a870efd0e4ea75c6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a870efd0e4ea75c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a870efd0e4ea75c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a870efd0e4ea75c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a870efd0e4ea75c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a870efd0e4ea75c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a870efd0e4ea75c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a870efd0e4ea75c6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a870efd0e4ea75c6)]
    #[bench::space_run(args = (8usize), setup = setup_native_a870efd0e4ea75c6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a870efd0e4ea75c6)]
    #[bench::alternating(args = (10usize), setup = setup_native_a870efd0e4ea75c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a870efd0e4ea75c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a870efd0e4ea75c6)]
    fn native_a870efd0e4ea75c6(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a870efd0e4ea75c6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a870efd0e4ea75c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A870EFD0E4EA75C6,
        GROUP_NAME,
        "count_rust_await_break_case_catch_a870efd0e4ea75c6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a870efd0e4ea75c6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a870efd0e4ea75c6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a870efd0e4ea75c6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a870efd0e4ea75c6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a870efd0e4ea75c6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a870efd0e4ea75c6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a870efd0e4ea75c6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a870efd0e4ea75c6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a870efd0e4ea75c6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a870efd0e4ea75c6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a870efd0e4ea75c6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a870efd0e4ea75c6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a870efd0e4ea75c6)]
    fn reference_a870efd0e4ea75c6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a870efd0e4ea75c6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a4f3849e4b204d3d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A4F3849E4B204D3D,
        GROUP_NAME,
        "count_rust_fg_bg_0_1_a4f3849e4b204d3d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a4f3849e4b204d3d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a4f3849e4b204d3d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a4f3849e4b204d3d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a4f3849e4b204d3d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a4f3849e4b204d3d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a4f3849e4b204d3d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a4f3849e4b204d3d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a4f3849e4b204d3d)]
    #[bench::space_run(args = (8usize), setup = setup_native_a4f3849e4b204d3d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a4f3849e4b204d3d)]
    #[bench::alternating(args = (10usize), setup = setup_native_a4f3849e4b204d3d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a4f3849e4b204d3d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a4f3849e4b204d3d)]
    fn native_a4f3849e4b204d3d(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a4f3849e4b204d3d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a4f3849e4b204d3d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A4F3849E4B204D3D,
        GROUP_NAME,
        "count_rust_fg_bg_0_1_a4f3849e4b204d3d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a4f3849e4b204d3d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a4f3849e4b204d3d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a4f3849e4b204d3d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a4f3849e4b204d3d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a4f3849e4b204d3d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a4f3849e4b204d3d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a4f3849e4b204d3d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a4f3849e4b204d3d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a4f3849e4b204d3d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a4f3849e4b204d3d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a4f3849e4b204d3d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a4f3849e4b204d3d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a4f3849e4b204d3d)]
    fn reference_a4f3849e4b204d3d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a4f3849e4b204d3d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7783bfb3cef648ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7783BFB3CEF648FF,
        GROUP_NAME,
        "count_rust_fg_bg_xdigit_3_7783bfb3cef648ff"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7783bfb3cef648ff)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7783bfb3cef648ff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7783bfb3cef648ff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7783bfb3cef648ff)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7783bfb3cef648ff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7783bfb3cef648ff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7783bfb3cef648ff)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7783bfb3cef648ff)]
    #[bench::space_run(args = (8usize), setup = setup_native_7783bfb3cef648ff)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7783bfb3cef648ff)]
    #[bench::alternating(args = (10usize), setup = setup_native_7783bfb3cef648ff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7783bfb3cef648ff)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7783bfb3cef648ff)]
    fn native_7783bfb3cef648ff(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7783bfb3cef648ff"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7783bfb3cef648ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7783BFB3CEF648FF,
        GROUP_NAME,
        "count_rust_fg_bg_xdigit_3_7783bfb3cef648ff"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7783bfb3cef648ff)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7783bfb3cef648ff)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7783bfb3cef648ff)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7783bfb3cef648ff)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7783bfb3cef648ff)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7783bfb3cef648ff)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7783bfb3cef648ff)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7783bfb3cef648ff)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7783bfb3cef648ff)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7783bfb3cef648ff)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7783bfb3cef648ff)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7783bfb3cef648ff)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7783bfb3cef648ff)]
    fn reference_7783bfb3cef648ff(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7783bfb3cef648ff"
        );
        std::hint::black_box(result)
    }
    fn setup_native_83769dcbc873c026(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_83769DCBC873C026,
        GROUP_NAME,
        "count_rust_fg_bg_xdigit_6_83769dcbc873c026"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_83769dcbc873c026)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_83769dcbc873c026)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_83769dcbc873c026)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_83769dcbc873c026)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_83769dcbc873c026)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_83769dcbc873c026)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_83769dcbc873c026)]
    #[bench::zero_run(args = (7usize), setup = setup_native_83769dcbc873c026)]
    #[bench::space_run(args = (8usize), setup = setup_native_83769dcbc873c026)]
    #[bench::newline_run(args = (9usize), setup = setup_native_83769dcbc873c026)]
    #[bench::alternating(args = (10usize), setup = setup_native_83769dcbc873c026)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_83769dcbc873c026)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_83769dcbc873c026)]
    fn native_83769dcbc873c026(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_83769dcbc873c026"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_83769dcbc873c026(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_83769DCBC873C026,
        GROUP_NAME,
        "count_rust_fg_bg_xdigit_6_83769dcbc873c026"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_83769dcbc873c026)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_83769dcbc873c026)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_83769dcbc873c026)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_83769dcbc873c026)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_83769dcbc873c026)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_83769dcbc873c026)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_83769dcbc873c026)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_83769dcbc873c026)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_83769dcbc873c026)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_83769dcbc873c026)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_83769dcbc873c026)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_83769dcbc873c026)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_83769dcbc873c026)]
    fn reference_83769dcbc873c026(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_83769dcbc873c026"
        );
        std::hint::black_box(result)
    }
    fn setup_native_16ee740d6dfffb2f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_16EE740D6DFFFB2F,
        GROUP_NAME,
        "count_rust_macosx_x86_64_arm64_16ee740d6dfffb2f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_16ee740d6dfffb2f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_16ee740d6dfffb2f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_16ee740d6dfffb2f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_16ee740d6dfffb2f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_16ee740d6dfffb2f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_16ee740d6dfffb2f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_16ee740d6dfffb2f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_16ee740d6dfffb2f)]
    #[bench::space_run(args = (8usize), setup = setup_native_16ee740d6dfffb2f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_16ee740d6dfffb2f)]
    #[bench::alternating(args = (10usize), setup = setup_native_16ee740d6dfffb2f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_16ee740d6dfffb2f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_16ee740d6dfffb2f)]
    fn native_16ee740d6dfffb2f(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_16ee740d6dfffb2f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_16ee740d6dfffb2f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_16EE740D6DFFFB2F,
        GROUP_NAME,
        "count_rust_macosx_x86_64_arm64_16ee740d6dfffb2f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_16ee740d6dfffb2f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_16ee740d6dfffb2f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_16ee740d6dfffb2f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_16ee740d6dfffb2f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_16ee740d6dfffb2f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_16ee740d6dfffb2f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_16ee740d6dfffb2f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_16ee740d6dfffb2f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_16ee740d6dfffb2f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_16ee740d6dfffb2f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_16ee740d6dfffb2f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_16ee740d6dfffb2f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_16ee740d6dfffb2f)]
    fn reference_16ee740d6dfffb2f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_16ee740d6dfffb2f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a597440d06faae9a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A597440D06FAAE9A,
        GROUP_NAME,
        "count_rust_info_welcome_to_sbt_a597440d06faae9a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a597440d06faae9a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a597440d06faae9a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a597440d06faae9a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a597440d06faae9a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a597440d06faae9a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a597440d06faae9a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a597440d06faae9a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a597440d06faae9a)]
    #[bench::space_run(args = (8usize), setup = setup_native_a597440d06faae9a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a597440d06faae9a)]
    #[bench::alternating(args = (10usize), setup = setup_native_a597440d06faae9a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a597440d06faae9a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a597440d06faae9a)]
    fn native_a597440d06faae9a(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a597440d06faae9a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a597440d06faae9a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A597440D06FAAE9A,
        GROUP_NAME,
        "count_rust_info_welcome_to_sbt_a597440d06faae9a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a597440d06faae9a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a597440d06faae9a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a597440d06faae9a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a597440d06faae9a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a597440d06faae9a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a597440d06faae9a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a597440d06faae9a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a597440d06faae9a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a597440d06faae9a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a597440d06faae9a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a597440d06faae9a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a597440d06faae9a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a597440d06faae9a)]
    fn reference_a597440d06faae9a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a597440d06faae9a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1bf97e641ba28885(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1BF97E641BA28885,
        GROUP_NAME,
        "count_rust_readme_md_txt_1bf97e641ba28885"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1bf97e641ba28885)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1bf97e641ba28885)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1bf97e641ba28885)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1bf97e641ba28885)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1bf97e641ba28885)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1bf97e641ba28885)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1bf97e641ba28885)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1bf97e641ba28885)]
    #[bench::space_run(args = (8usize), setup = setup_native_1bf97e641ba28885)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1bf97e641ba28885)]
    #[bench::alternating(args = (10usize), setup = setup_native_1bf97e641ba28885)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1bf97e641ba28885)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1bf97e641ba28885)]
    fn native_1bf97e641ba28885(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1bf97e641ba28885"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1bf97e641ba28885(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1BF97E641BA28885,
        GROUP_NAME,
        "count_rust_readme_md_txt_1bf97e641ba28885"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1bf97e641ba28885)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1bf97e641ba28885)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1bf97e641ba28885)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1bf97e641ba28885)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1bf97e641ba28885)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1bf97e641ba28885)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1bf97e641ba28885)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1bf97e641ba28885)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1bf97e641ba28885)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1bf97e641ba28885)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1bf97e641ba28885)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1bf97e641ba28885)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1bf97e641ba28885)]
    fn reference_1bf97e641ba28885(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1bf97e641ba28885"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7f3c80cdd744d506(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7F3C80CDD744D506,
        GROUP_NAME,
        "count_rust_pattern_7f3c80cdd744d506"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7f3c80cdd744d506)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7f3c80cdd744d506)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7f3c80cdd744d506)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7f3c80cdd744d506)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7f3c80cdd744d506)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7f3c80cdd744d506)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7f3c80cdd744d506)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7f3c80cdd744d506)]
    #[bench::space_run(args = (8usize), setup = setup_native_7f3c80cdd744d506)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7f3c80cdd744d506)]
    #[bench::alternating(args = (10usize), setup = setup_native_7f3c80cdd744d506)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7f3c80cdd744d506)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7f3c80cdd744d506)]
    fn native_7f3c80cdd744d506(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7f3c80cdd744d506"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7f3c80cdd744d506(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7F3C80CDD744D506,
        GROUP_NAME,
        "count_rust_pattern_7f3c80cdd744d506"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7f3c80cdd744d506)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7f3c80cdd744d506)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7f3c80cdd744d506)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7f3c80cdd744d506)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7f3c80cdd744d506)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7f3c80cdd744d506)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7f3c80cdd744d506)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7f3c80cdd744d506)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7f3c80cdd744d506)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7f3c80cdd744d506)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7f3c80cdd744d506)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7f3c80cdd744d506)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7f3c80cdd744d506)]
    fn reference_7f3c80cdd744d506(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7f3c80cdd744d506"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3a5d41d197efcc4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3A5D41D197EFCC4C,
        GROUP_NAME,
        "count_rust_a_za_z_3a5d41d197efcc4c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3a5d41d197efcc4c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3a5d41d197efcc4c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3a5d41d197efcc4c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3a5d41d197efcc4c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3a5d41d197efcc4c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3a5d41d197efcc4c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3a5d41d197efcc4c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3a5d41d197efcc4c)]
    #[bench::space_run(args = (8usize), setup = setup_native_3a5d41d197efcc4c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3a5d41d197efcc4c)]
    #[bench::alternating(args = (10usize), setup = setup_native_3a5d41d197efcc4c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3a5d41d197efcc4c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3a5d41d197efcc4c)]
    fn native_3a5d41d197efcc4c(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3a5d41d197efcc4c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3a5d41d197efcc4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3A5D41D197EFCC4C,
        GROUP_NAME,
        "count_rust_a_za_z_3a5d41d197efcc4c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3a5d41d197efcc4c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3a5d41d197efcc4c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3a5d41d197efcc4c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3a5d41d197efcc4c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3a5d41d197efcc4c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3a5d41d197efcc4c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3a5d41d197efcc4c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3a5d41d197efcc4c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3a5d41d197efcc4c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3a5d41d197efcc4c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3a5d41d197efcc4c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3a5d41d197efcc4c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3a5d41d197efcc4c)]
    fn reference_3a5d41d197efcc4c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3a5d41d197efcc4c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_425710167675e11a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_425710167675E11A,
        GROUP_NAME,
        "count_rust_a_za_z0_9_425710167675e11a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_425710167675e11a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_425710167675e11a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_425710167675e11a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_425710167675e11a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_425710167675e11a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_425710167675e11a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_425710167675e11a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_425710167675e11a)]
    #[bench::space_run(args = (8usize), setup = setup_native_425710167675e11a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_425710167675e11a)]
    #[bench::alternating(args = (10usize), setup = setup_native_425710167675e11a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_425710167675e11a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_425710167675e11a)]
    fn native_425710167675e11a(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_425710167675e11a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_425710167675e11a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_425710167675E11A,
        GROUP_NAME,
        "count_rust_a_za_z0_9_425710167675e11a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_425710167675e11a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_425710167675e11a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_425710167675e11a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_425710167675e11a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_425710167675e11a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_425710167675e11a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_425710167675e11a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_425710167675e11a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_425710167675e11a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_425710167675e11a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_425710167675e11a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_425710167675e11a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_425710167675e11a)]
    fn reference_425710167675e11a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_425710167675e11a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6dce7377f8edfd6b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6DCE7377F8EDFD6B,
        GROUP_NAME,
        "count_rust_track_browser_6dce7377f8edfd6b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6dce7377f8edfd6b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6dce7377f8edfd6b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6dce7377f8edfd6b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6dce7377f8edfd6b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6dce7377f8edfd6b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6dce7377f8edfd6b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6dce7377f8edfd6b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6dce7377f8edfd6b)]
    #[bench::space_run(args = (8usize), setup = setup_native_6dce7377f8edfd6b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6dce7377f8edfd6b)]
    #[bench::alternating(args = (10usize), setup = setup_native_6dce7377f8edfd6b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6dce7377f8edfd6b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6dce7377f8edfd6b)]
    fn native_6dce7377f8edfd6b(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6dce7377f8edfd6b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6dce7377f8edfd6b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6DCE7377F8EDFD6B,
        GROUP_NAME,
        "count_rust_track_browser_6dce7377f8edfd6b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6dce7377f8edfd6b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6dce7377f8edfd6b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6dce7377f8edfd6b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6dce7377f8edfd6b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6dce7377f8edfd6b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6dce7377f8edfd6b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6dce7377f8edfd6b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6dce7377f8edfd6b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6dce7377f8edfd6b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6dce7377f8edfd6b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6dce7377f8edfd6b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6dce7377f8edfd6b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6dce7377f8edfd6b)]
    fn reference_6dce7377f8edfd6b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6dce7377f8edfd6b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4e482badd9f6aeb8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4E482BADD9F6AEB8,
        GROUP_NAME,
        "count_rust_mi_applicationintent_readonl_4e482badd9f6aeb8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4e482badd9f6aeb8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4e482badd9f6aeb8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4e482badd9f6aeb8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4e482badd9f6aeb8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4e482badd9f6aeb8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4e482badd9f6aeb8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4e482badd9f6aeb8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4e482badd9f6aeb8)]
    #[bench::space_run(args = (8usize), setup = setup_native_4e482badd9f6aeb8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4e482badd9f6aeb8)]
    #[bench::alternating(args = (10usize), setup = setup_native_4e482badd9f6aeb8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4e482badd9f6aeb8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4e482badd9f6aeb8)]
    fn native_4e482badd9f6aeb8(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4e482badd9f6aeb8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4e482badd9f6aeb8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4E482BADD9F6AEB8,
        GROUP_NAME,
        "count_rust_mi_applicationintent_readonl_4e482badd9f6aeb8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4e482badd9f6aeb8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4e482badd9f6aeb8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4e482badd9f6aeb8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4e482badd9f6aeb8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4e482badd9f6aeb8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4e482badd9f6aeb8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4e482badd9f6aeb8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4e482badd9f6aeb8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4e482badd9f6aeb8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4e482badd9f6aeb8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4e482badd9f6aeb8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4e482badd9f6aeb8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4e482badd9f6aeb8)]
    fn reference_4e482badd9f6aeb8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4e482badd9f6aeb8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_53c79253389ac2d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_53C79253389AC2D6,
        GROUP_NAME,
        "count_rust_i_b_part_chapter_53c79253389ac2d6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_53c79253389ac2d6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_53c79253389ac2d6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_53c79253389ac2d6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_53c79253389ac2d6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_53c79253389ac2d6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_53c79253389ac2d6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_53c79253389ac2d6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_53c79253389ac2d6)]
    #[bench::space_run(args = (8usize), setup = setup_native_53c79253389ac2d6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_53c79253389ac2d6)]
    #[bench::alternating(args = (10usize), setup = setup_native_53c79253389ac2d6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_53c79253389ac2d6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_53c79253389ac2d6)]
    fn native_53c79253389ac2d6(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_53c79253389ac2d6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_53c79253389ac2d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_53C79253389AC2D6,
        GROUP_NAME,
        "count_rust_i_b_part_chapter_53c79253389ac2d6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_53c79253389ac2d6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_53c79253389ac2d6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_53c79253389ac2d6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_53c79253389ac2d6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_53c79253389ac2d6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_53c79253389ac2d6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_53c79253389ac2d6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_53c79253389ac2d6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_53c79253389ac2d6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_53c79253389ac2d6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_53c79253389ac2d6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_53c79253389ac2d6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_53c79253389ac2d6)]
    fn reference_53c79253389ac2d6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_53c79253389ac2d6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a499f18c5604301e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A499F18C5604301E,
        GROUP_NAME,
        "count_rust_b_hmm_mm_mhm_a499f18c5604301e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a499f18c5604301e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a499f18c5604301e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a499f18c5604301e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a499f18c5604301e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a499f18c5604301e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a499f18c5604301e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a499f18c5604301e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a499f18c5604301e)]
    #[bench::space_run(args = (8usize), setup = setup_native_a499f18c5604301e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a499f18c5604301e)]
    #[bench::alternating(args = (10usize), setup = setup_native_a499f18c5604301e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a499f18c5604301e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a499f18c5604301e)]
    fn native_a499f18c5604301e(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a499f18c5604301e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a499f18c5604301e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A499F18C5604301E,
        GROUP_NAME,
        "count_rust_b_hmm_mm_mhm_a499f18c5604301e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a499f18c5604301e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a499f18c5604301e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a499f18c5604301e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a499f18c5604301e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a499f18c5604301e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a499f18c5604301e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a499f18c5604301e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a499f18c5604301e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a499f18c5604301e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a499f18c5604301e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a499f18c5604301e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a499f18c5604301e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a499f18c5604301e)]
    fn reference_a499f18c5604301e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a499f18c5604301e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6ca43a548d2d1ad4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6CA43A548D2D1AD4,
        GROUP_NAME,
        "count_rust_b_proxy_pass_proxy_6ca43a548d2d1ad4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6ca43a548d2d1ad4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6ca43a548d2d1ad4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6ca43a548d2d1ad4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6ca43a548d2d1ad4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6ca43a548d2d1ad4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6ca43a548d2d1ad4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6ca43a548d2d1ad4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6ca43a548d2d1ad4)]
    #[bench::space_run(args = (8usize), setup = setup_native_6ca43a548d2d1ad4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6ca43a548d2d1ad4)]
    #[bench::alternating(args = (10usize), setup = setup_native_6ca43a548d2d1ad4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6ca43a548d2d1ad4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6ca43a548d2d1ad4)]
    fn native_6ca43a548d2d1ad4(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6ca43a548d2d1ad4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6ca43a548d2d1ad4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6CA43A548D2D1AD4,
        GROUP_NAME,
        "count_rust_b_proxy_pass_proxy_6ca43a548d2d1ad4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6ca43a548d2d1ad4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6ca43a548d2d1ad4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6ca43a548d2d1ad4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6ca43a548d2d1ad4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6ca43a548d2d1ad4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6ca43a548d2d1ad4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6ca43a548d2d1ad4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6ca43a548d2d1ad4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6ca43a548d2d1ad4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6ca43a548d2d1ad4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6ca43a548d2d1ad4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6ca43a548d2d1ad4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6ca43a548d2d1ad4)]
    fn reference_6ca43a548d2d1ad4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6ca43a548d2d1ad4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2f3036891dc23778(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2F3036891DC23778,
        GROUP_NAME,
        "count_rust_bzxlk_p_alg_agjhy2lpau_2f3036891dc23778"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2f3036891dc23778)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2f3036891dc23778)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2f3036891dc23778)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2f3036891dc23778)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2f3036891dc23778)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2f3036891dc23778)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2f3036891dc23778)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2f3036891dc23778)]
    #[bench::space_run(args = (8usize), setup = setup_native_2f3036891dc23778)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2f3036891dc23778)]
    #[bench::alternating(args = (10usize), setup = setup_native_2f3036891dc23778)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2f3036891dc23778)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2f3036891dc23778)]
    fn native_2f3036891dc23778(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2f3036891dc23778"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2f3036891dc23778(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2F3036891DC23778,
        GROUP_NAME,
        "count_rust_bzxlk_p_alg_agjhy2lpau_2f3036891dc23778"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2f3036891dc23778)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2f3036891dc23778)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2f3036891dc23778)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2f3036891dc23778)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2f3036891dc23778)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2f3036891dc23778)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2f3036891dc23778)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2f3036891dc23778)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2f3036891dc23778)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2f3036891dc23778)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2f3036891dc23778)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2f3036891dc23778)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2f3036891dc23778)]
    fn reference_2f3036891dc23778(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2f3036891dc23778"
        );
        std::hint::black_box(result)
    }
    fn setup_native_eca502ec5c851cdc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ECA502EC5C851CDC,
        GROUP_NAME,
        "count_rust_css_less_sass_scss_eca502ec5c851cdc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_eca502ec5c851cdc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_eca502ec5c851cdc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_eca502ec5c851cdc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_eca502ec5c851cdc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_eca502ec5c851cdc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_eca502ec5c851cdc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_eca502ec5c851cdc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_eca502ec5c851cdc)]
    #[bench::space_run(args = (8usize), setup = setup_native_eca502ec5c851cdc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_eca502ec5c851cdc)]
    #[bench::alternating(args = (10usize), setup = setup_native_eca502ec5c851cdc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_eca502ec5c851cdc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_eca502ec5c851cdc)]
    fn native_eca502ec5c851cdc(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_eca502ec5c851cdc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eca502ec5c851cdc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ECA502EC5C851CDC,
        GROUP_NAME,
        "count_rust_css_less_sass_scss_eca502ec5c851cdc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eca502ec5c851cdc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eca502ec5c851cdc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eca502ec5c851cdc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eca502ec5c851cdc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eca502ec5c851cdc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eca502ec5c851cdc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eca502ec5c851cdc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eca502ec5c851cdc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eca502ec5c851cdc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eca502ec5c851cdc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eca502ec5c851cdc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eca502ec5c851cdc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eca502ec5c851cdc)]
    fn reference_eca502ec5c851cdc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eca502ec5c851cdc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d0e3592592ae02d0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D0E3592592AE02D0,
        GROUP_NAME,
        "count_rust_i_b_loong_arch_d0e3592592ae02d0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d0e3592592ae02d0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d0e3592592ae02d0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d0e3592592ae02d0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d0e3592592ae02d0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d0e3592592ae02d0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d0e3592592ae02d0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d0e3592592ae02d0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d0e3592592ae02d0)]
    #[bench::space_run(args = (8usize), setup = setup_native_d0e3592592ae02d0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d0e3592592ae02d0)]
    #[bench::alternating(args = (10usize), setup = setup_native_d0e3592592ae02d0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d0e3592592ae02d0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d0e3592592ae02d0)]
    fn native_d0e3592592ae02d0(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d0e3592592ae02d0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d0e3592592ae02d0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D0E3592592AE02D0,
        GROUP_NAME,
        "count_rust_i_b_loong_arch_d0e3592592ae02d0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d0e3592592ae02d0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d0e3592592ae02d0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d0e3592592ae02d0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d0e3592592ae02d0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d0e3592592ae02d0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d0e3592592ae02d0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d0e3592592ae02d0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d0e3592592ae02d0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d0e3592592ae02d0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d0e3592592ae02d0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d0e3592592ae02d0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d0e3592592ae02d0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d0e3592592ae02d0)]
    fn reference_d0e3592592ae02d0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d0e3592592ae02d0"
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
                criterion::BenchmarkId::new(NATIVE_41CE39D0C6C2226F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_41ce39d0c6c2226f(regime);
                    bencher.iter(|| native_41ce39d0c6c2226f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_41CE39D0C6C2226F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_41ce39d0c6c2226f(regime);
                    bencher.iter(|| reference_41ce39d0c6c2226f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5FD50C0A31503851.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5fd50c0a31503851(regime);
                    bencher.iter(|| native_5fd50c0a31503851(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5FD50C0A31503851.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5fd50c0a31503851(regime);
                    bencher.iter(|| reference_5fd50c0a31503851(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_141F7ADDFA691EC7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_141f7addfa691ec7(regime);
                    bencher.iter(|| native_141f7addfa691ec7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_141F7ADDFA691EC7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_141f7addfa691ec7(regime);
                    bencher.iter(|| reference_141f7addfa691ec7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_12D8214F6384E42F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_12d8214f6384e42f(regime);
                    bencher.iter(|| native_12d8214f6384e42f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_12D8214F6384E42F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_12d8214f6384e42f(regime);
                    bencher.iter(|| reference_12d8214f6384e42f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_05C4B62463818DF7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_05c4b62463818df7(regime);
                    bencher.iter(|| native_05c4b62463818df7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_05C4B62463818DF7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_05c4b62463818df7(regime);
                    bencher.iter(|| reference_05c4b62463818df7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DC879F19E3F852B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dc879f19e3f852b0(regime);
                    bencher.iter(|| native_dc879f19e3f852b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DC879F19E3F852B0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dc879f19e3f852b0(regime);
                    bencher.iter(|| reference_dc879f19e3f852b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_08E07F39B8519AB5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_08e07f39b8519ab5(regime);
                    bencher.iter(|| native_08e07f39b8519ab5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_08E07F39B8519AB5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_08e07f39b8519ab5(regime);
                    bencher.iter(|| reference_08e07f39b8519ab5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E69F4EFA085FA6AC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e69f4efa085fa6ac(regime);
                    bencher.iter(|| native_e69f4efa085fa6ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E69F4EFA085FA6AC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e69f4efa085fa6ac(regime);
                    bencher.iter(|| reference_e69f4efa085fa6ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9C8F65A94D50431F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9c8f65a94d50431f(regime);
                    bencher.iter(|| native_9c8f65a94d50431f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9C8F65A94D50431F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9c8f65a94d50431f(regime);
                    bencher.iter(|| reference_9c8f65a94d50431f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4059BEDC3A87FFE4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4059bedc3a87ffe4(regime);
                    bencher.iter(|| native_4059bedc3a87ffe4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4059BEDC3A87FFE4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4059bedc3a87ffe4(regime);
                    bencher.iter(|| reference_4059bedc3a87ffe4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_948AFAF8BA6E12BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_948afaf8ba6e12be(regime);
                    bencher.iter(|| native_948afaf8ba6e12be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_948AFAF8BA6E12BE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_948afaf8ba6e12be(regime);
                    bencher.iter(|| reference_948afaf8ba6e12be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8F429438069A142B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8f429438069a142b(regime);
                    bencher.iter(|| native_8f429438069a142b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8F429438069A142B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8f429438069a142b(regime);
                    bencher.iter(|| reference_8f429438069a142b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EFD689BF606CC14D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_efd689bf606cc14d(regime);
                    bencher.iter(|| native_efd689bf606cc14d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EFD689BF606CC14D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_efd689bf606cc14d(regime);
                    bencher.iter(|| reference_efd689bf606cc14d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FA68A0C47E27A454.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fa68a0c47e27a454(regime);
                    bencher.iter(|| native_fa68a0c47e27a454(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FA68A0C47E27A454.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fa68a0c47e27a454(regime);
                    bencher.iter(|| reference_fa68a0c47e27a454(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A870EFD0E4EA75C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a870efd0e4ea75c6(regime);
                    bencher.iter(|| native_a870efd0e4ea75c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A870EFD0E4EA75C6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a870efd0e4ea75c6(regime);
                    bencher.iter(|| reference_a870efd0e4ea75c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A4F3849E4B204D3D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a4f3849e4b204d3d(regime);
                    bencher.iter(|| native_a4f3849e4b204d3d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A4F3849E4B204D3D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a4f3849e4b204d3d(regime);
                    bencher.iter(|| reference_a4f3849e4b204d3d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7783BFB3CEF648FF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7783bfb3cef648ff(regime);
                    bencher.iter(|| native_7783bfb3cef648ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7783BFB3CEF648FF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7783bfb3cef648ff(regime);
                    bencher.iter(|| reference_7783bfb3cef648ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_83769DCBC873C026.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_83769dcbc873c026(regime);
                    bencher.iter(|| native_83769dcbc873c026(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_83769DCBC873C026.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_83769dcbc873c026(regime);
                    bencher.iter(|| reference_83769dcbc873c026(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_16EE740D6DFFFB2F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_16ee740d6dfffb2f(regime);
                    bencher.iter(|| native_16ee740d6dfffb2f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_16EE740D6DFFFB2F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_16ee740d6dfffb2f(regime);
                    bencher.iter(|| reference_16ee740d6dfffb2f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A597440D06FAAE9A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a597440d06faae9a(regime);
                    bencher.iter(|| native_a597440d06faae9a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A597440D06FAAE9A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a597440d06faae9a(regime);
                    bencher.iter(|| reference_a597440d06faae9a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1BF97E641BA28885.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1bf97e641ba28885(regime);
                    bencher.iter(|| native_1bf97e641ba28885(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1BF97E641BA28885.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1bf97e641ba28885(regime);
                    bencher.iter(|| reference_1bf97e641ba28885(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7F3C80CDD744D506.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7f3c80cdd744d506(regime);
                    bencher.iter(|| native_7f3c80cdd744d506(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7F3C80CDD744D506.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7f3c80cdd744d506(regime);
                    bencher.iter(|| reference_7f3c80cdd744d506(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3A5D41D197EFCC4C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3a5d41d197efcc4c(regime);
                    bencher.iter(|| native_3a5d41d197efcc4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3A5D41D197EFCC4C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3a5d41d197efcc4c(regime);
                    bencher.iter(|| reference_3a5d41d197efcc4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_425710167675E11A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_425710167675e11a(regime);
                    bencher.iter(|| native_425710167675e11a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_425710167675E11A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_425710167675e11a(regime);
                    bencher.iter(|| reference_425710167675e11a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6DCE7377F8EDFD6B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6dce7377f8edfd6b(regime);
                    bencher.iter(|| native_6dce7377f8edfd6b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6DCE7377F8EDFD6B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6dce7377f8edfd6b(regime);
                    bencher.iter(|| reference_6dce7377f8edfd6b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4E482BADD9F6AEB8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4e482badd9f6aeb8(regime);
                    bencher.iter(|| native_4e482badd9f6aeb8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4E482BADD9F6AEB8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4e482badd9f6aeb8(regime);
                    bencher.iter(|| reference_4e482badd9f6aeb8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_53C79253389AC2D6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_53c79253389ac2d6(regime);
                    bencher.iter(|| native_53c79253389ac2d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_53C79253389AC2D6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_53c79253389ac2d6(regime);
                    bencher.iter(|| reference_53c79253389ac2d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A499F18C5604301E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a499f18c5604301e(regime);
                    bencher.iter(|| native_a499f18c5604301e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A499F18C5604301E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a499f18c5604301e(regime);
                    bencher.iter(|| reference_a499f18c5604301e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6CA43A548D2D1AD4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6ca43a548d2d1ad4(regime);
                    bencher.iter(|| native_6ca43a548d2d1ad4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6CA43A548D2D1AD4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6ca43a548d2d1ad4(regime);
                    bencher.iter(|| reference_6ca43a548d2d1ad4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2F3036891DC23778.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2f3036891dc23778(regime);
                    bencher.iter(|| native_2f3036891dc23778(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2F3036891DC23778.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2f3036891dc23778(regime);
                    bencher.iter(|| reference_2f3036891dc23778(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ECA502EC5C851CDC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_eca502ec5c851cdc(regime);
                    bencher.iter(|| native_eca502ec5c851cdc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ECA502EC5C851CDC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eca502ec5c851cdc(regime);
                    bencher.iter(|| reference_eca502ec5c851cdc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D0E3592592AE02D0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d0e3592592ae02d0(regime);
                    bencher.iter(|| native_d0e3592592ae02d0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D0E3592592AE02D0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d0e3592592ae02d0(regime);
                    bencher.iter(|| reference_d0e3592592ae02d0(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_41CE39D0C6C2226F , REFERENCE_41CE39D0C6C2226F , NATIVE_5FD50C0A31503851 , REFERENCE_5FD50C0A31503851 , NATIVE_141F7ADDFA691EC7 , REFERENCE_141F7ADDFA691EC7 , NATIVE_12D8214F6384E42F , REFERENCE_12D8214F6384E42F , NATIVE_05C4B62463818DF7 , REFERENCE_05C4B62463818DF7 , NATIVE_DC879F19E3F852B0 , REFERENCE_DC879F19E3F852B0 , NATIVE_08E07F39B8519AB5 , REFERENCE_08E07F39B8519AB5 , NATIVE_E69F4EFA085FA6AC , REFERENCE_E69F4EFA085FA6AC , NATIVE_9C8F65A94D50431F , REFERENCE_9C8F65A94D50431F , NATIVE_4059BEDC3A87FFE4 , REFERENCE_4059BEDC3A87FFE4 , NATIVE_948AFAF8BA6E12BE , REFERENCE_948AFAF8BA6E12BE , NATIVE_8F429438069A142B , REFERENCE_8F429438069A142B , NATIVE_EFD689BF606CC14D , REFERENCE_EFD689BF606CC14D , NATIVE_FA68A0C47E27A454 , REFERENCE_FA68A0C47E27A454 , NATIVE_A870EFD0E4EA75C6 , REFERENCE_A870EFD0E4EA75C6 , NATIVE_A4F3849E4B204D3D , REFERENCE_A4F3849E4B204D3D , NATIVE_7783BFB3CEF648FF , REFERENCE_7783BFB3CEF648FF , NATIVE_83769DCBC873C026 , REFERENCE_83769DCBC873C026 , NATIVE_16EE740D6DFFFB2F , REFERENCE_16EE740D6DFFFB2F , NATIVE_A597440D06FAAE9A , REFERENCE_A597440D06FAAE9A , NATIVE_1BF97E641BA28885 , REFERENCE_1BF97E641BA28885 , NATIVE_7F3C80CDD744D506 , REFERENCE_7F3C80CDD744D506 , NATIVE_3A5D41D197EFCC4C , REFERENCE_3A5D41D197EFCC4C , NATIVE_425710167675E11A , REFERENCE_425710167675E11A , NATIVE_6DCE7377F8EDFD6B , REFERENCE_6DCE7377F8EDFD6B , NATIVE_4E482BADD9F6AEB8 , REFERENCE_4E482BADD9F6AEB8 , NATIVE_53C79253389AC2D6 , REFERENCE_53C79253389AC2D6 , NATIVE_A499F18C5604301E , REFERENCE_A499F18C5604301E , NATIVE_6CA43A548D2D1AD4 , REFERENCE_6CA43A548D2D1AD4 , NATIVE_2F3036891DC23778 , REFERENCE_2F3036891DC23778 , NATIVE_ECA502EC5C851CDC , REFERENCE_ECA502EC5C851CDC , NATIVE_D0E3592592AE02D0 , REFERENCE_D0E3592592AE02D0] , } , } ,);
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
