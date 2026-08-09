//! Count workloads for related rust expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_rust_alternation_unicode_anchored_002";
regexity::regex!(
    Native0,
    "^desc\\[(?P<UR>UR\\d+|URZ)\\]\\[(?P<Inner>[^\\]]+)\\]$",
    dialect = Rust
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Native1,
    "^ios_(?:\\d+)_(?:\\d+)_(?P<arch>.+)_(?:iphoneos|iphonesimulator)$",
    dialect = Rust
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Native2,
    "(?i)^/\\s*<amd-module.*?name\\s*=\\s*(?:(?:'([^']*)')|(?:\"([^\"]*)\")).*?/>",
    dialect = Rust
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Native3,
    "^/\\s*<reference\\s*(types|path|lib)\\s*=\\s*[\"|'](.*)[\"|']",
    dialect = Rust
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Native4, "^wsl(\\.exe)?($|\\s)", dialect = Rust);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Native5,
    "(?s)^automatic (aggressive )?(vacuum|analyze) of table \"([^\"]+)\"(.*)$",
    dialect = Rust
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Native6,
    "^<@!?\\d+>\\s*(:translate:|/translate)(\\s|$)",
    dialect = Rust
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Native7,
    "^canceling (?:statement|autovacuum task) due to (.+)$",
    dialect = Rust
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Native8,
    "^\\[info\\] (?:Passed|Failed): Total \\d+, Failed (\\d+), Errors (\\d+), Passed (\\d+)",
    dialect = Rust
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Native9,
    "(?i)^(?:article|aside|blockquote|body|button|canvas|caption|col|colgroup|dd|div|dl|dt|embed|fieldset|figcaption|figure|footer|form|h1|h2|h3|h4|h5|h6|header|hgroup|li|map|object|ol|output|p|pre|progress|section|table|tbody|textarea|tfoot|thead|tr|ul|video)$",
    dialect = Rust
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Native10, "^(?:[-*•]\\s+|\\d+\\.\\s+)", dialect = Rust);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Native11, "^(?:\\s|$)", dialect = Rust);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Native12,
    "(?m)^\\s*name\\s*:\\s*(?:\\\"(?P<double>[^\\\"]+)\\\"|'(?P<single>[^']+)')\\s*,?\\s*$",
    dialect = Rust
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Native13,
    "(?m)^version( |\\s*=\\s*)['\"](?P<version>[^'\"]+)['\"]$",
    dialect = Rust
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Native14,
    "(?m)^###\\s+\\[([^\\]]+)\\]\\s+(user|assistant)\\s*$",
    dialect = Rust
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Native15,
    "(?m)^Release:\\s*([0-9]{8}-[0-9]{6})(?:\\s|$)",
    dialect = Rust
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Native16,
    "(?m)^ID=(?:\"([^\"]*)\"|(.*))\\s*$",
    dialect = Rust
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Native17,
    "(?i)\\b(quý)\\s+(\\d{1,2}|IV|III|II|I)\\s*/\\s*(\\d{4})\\b",
    dialect = Rust
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Native18,
    "(?i)\\b(mùng|mồng)\\s+ngày\\s+(\\S+)",
    dialect = Rust
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Native19,
    "(?i)\\b((?:binding_token|access_token|token|code)=)([^\\s&\"'<>]+)",
    dialect = Rust
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Native20,
    "(?i)\\b(\\d+)g\\s*(sáng|trưa|chiều|tối|khuya)\\b",
    dialect = Rust
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Native21,
    "(?i)\\b(\\d{1,2})[:\\.](\\d{2})\\s*(?:(am|pm|a\\.m\\.|p\\.m\\.|malam|petang))",
    dialect = Rust
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Native22,
    "(?i)\\b(\\d{1,2})\\s*(am|pm|a\\.m\\.|p\\.m\\.|malam|petang|pagi|siang|tengah hari)\\b",
    dialect = Rust
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Native23, "(?i)\\b(feat|ft|prod|with)\\b.*", dialect = Rust);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Native24,
    "(?i)\\b(error|exception|fail(?:ed|ure)?|fatal|critical|crash|panic)\\b",
    dialect = Rust
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Native25,
    "(?i)\\b(important|note|todo|fixme|hack|xxx|bug|fix)\\b",
    dialect = Rust
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Native26,
    "(?i)\\b(authorization|proxy-authorization)\\s*[:=]\\s*(bearer|basic)?\\s*[A-Za-z0-9._~+/=-]+",
    dialect = Rust
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Native27,
    "(?i)\\b(cookie|set-cookie)\\s*[:=]\\s*[^\\r\\n]+",
    dialect = Rust
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Native28,
    "(?i)\\b(hf_[A-Za-z0-9]{16,}|github_pat_[A-Za-z0-9_]{20,}|ghp_[A-Za-z0-9]{20,}|sk-[A-Za-z0-9]{20,})\\b",
    dialect = Rust
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Native29,
    "(?i)\\b(từ|ngày|hôm)\\s+(\\d{1,2})/(\\d{1,2})\\s*(đến hết|đến|tới|-|–)\\s*(\\d{1,2})/(\\d{1,2})\\b",
    dialect = Rust
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Native30,
    "(?i)\\b(short|shorts|mini|mini[\\s.\\-_]?episode|ova|special|specials|skit|sketch|chibi|micro|webisode|vignette|interlude)\\b",
    dialect = Rust
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Native31,
    "(?i)\\b(security|auth|password|secret|token)\\b",
    dialect = Rust
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 14746usize,
        id: "257ba9ee94cbfbea",
        pattern: "^desc\\[(?P<UR>UR\\d+|URZ)\\]\\[(?P<Inner>[^\\]]+)\\]$",
        engine: "Rust regex",
        url: "https://github.com/kacper-daftcode/cubit/blob/1eb8dc68d977c323fb6a24a60b8b76cc0813bc59/src/parser.rs#L34",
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
        index: 12683usize,
        id: "c857224fdfa06da7",
        pattern: "^ios_(?:\\d+)_(?:\\d+)_(?P<arch>.+)_(?:iphoneos|iphonesimulator)$",
        engine: "Rust regex",
        url: "https://github.com/PyO3/maturin/blob/479658ad9bce22c6e4955b2e47182111c166e37c/src/target/legacy_py.rs#L12",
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
        index: 1564usize,
        id: "c114f8e2a5da7487",
        pattern: "(?i)^/\\s*<amd-module.*?name\\s*=\\s*(?:(?:'([^']*)')|(?:\"([^\"]*)\")).*?/>",
        engine: "Rust regex",
        url: "https://github.com/swc-project/swc/blob/b4d11a99fd79c54486a9466c1477a9eb0e07b443/crates/swc_ecma_transforms_module/src/amd.rs#L533",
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
        index: 10459usize,
        id: "3e00ac2c8a2ff615",
        pattern: "^/\\s*<reference\\s*(types|path|lib)\\s*=\\s*[\"|'](.*)[\"|']",
        engine: "Rust regex",
        url: "https://github.com/denoland/deno_lint/blob/2dd8ec6b3796d4ae3a455456fa63b22f123e5cab/src/rules/triple_slash_reference.rs#L67",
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
        index: 14194usize,
        id: "03ae745cab9296fb",
        pattern: "^wsl(\\.exe)?($|\\s)",
        engine: "Rust regex",
        url: "https://github.com/warpdotdev/warp/blob/066ec71b736fc3755e29f58f733deadbdac3d1af/app/src/terminal/warpify/settings.rs#L237",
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
        index: 14228usize,
        id: "6473e3e5157c4c3b",
        pattern: "(?s)^automatic (aggressive )?(vacuum|analyze) of table \"([^\"]+)\"(.*)$",
        engine: "Rust regex",
        url: "https://github.com/PostHog/posthog/blob/bb9b07e671770c3fca26b2f1cc52a7a9000be94d/rust/pgcollector/src/logs/parse.rs#L252",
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
        index: 14738usize,
        id: "cbcb7fa05f03da67",
        pattern: "^<@!?\\d+>\\s*(:translate:|/translate)(\\s|$)",
        engine: "Rust regex",
        url: "https://github.com/msdrigg/roam/blob/17004fe86f1f94840051d3345cbcfaefafeda3d2/backend/src/discord.rs#L1137",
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
        index: 14232usize,
        id: "2da9cd634344a0d4",
        pattern: "^canceling (?:statement|autovacuum task) due to (.+)$",
        engine: "Rust regex",
        url: "https://github.com/PostHog/posthog/blob/bb9b07e671770c3fca26b2f1cc52a7a9000be94d/rust/pgcollector/src/logs/parse.rs#L264",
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
        index: 14205usize,
        id: "931050b16d99428d",
        pattern: "^\\[info\\] (?:Passed|Failed): Total \\d+, Failed (\\d+), Errors (\\d+), Passed (\\d+)",
        engine: "Rust regex",
        url: "https://github.com/rtk-ai/rtk/blob/a93d63b9b99fbbdded5ce22cb83b9bc032b5b2a5/src/cmds/scala/sbt_cmd.rs#L21",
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
        index: 1524usize,
        id: "58a3008a9f2f72f3",
        pattern: "(?i)^(?:article|aside|blockquote|body|button|canvas|caption|col|colgroup|dd|div|dl|dt|embed|fieldset|figcaption|figure|footer|form|h1|h2|h3|h4|h5|h6|header|hgroup|li|map|object|ol|output|p|pre|progress|section|table|tbody|textarea|tfoot|thead|tr|ul|video)$",
        engine: "Rust regex",
        url: "https://github.com/medialab/xan/blob/60a89e5e2644400dec0f227f0d75ef3962ef92ed/src/moonblade/scrape.rs#L35",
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
        index: 14720usize,
        id: "49b56ecf11988c61",
        pattern: "^(?:[-*•]\\s+|\\d+\\.\\s+)",
        engine: "Rust regex",
        url: "https://github.com/0xSero/litter/blob/e5138f495f94a74d2897417404209fadd4213450/shared/rust-bridge/codex-mobile-client/src/parser.rs#L423",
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
        index: 9224usize,
        id: "68d29e270037d7ae",
        pattern: "^(?:\\s|$)",
        engine: "Rust regex",
        url: "https://github.com/facebook/buck2/blob/6200659522f23add84a9cd842e6689ba7556caca/starlark-rust/starlark/src/docs/parse.rs#L266",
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
        index: 14730usize,
        id: "b7acbecf9fa0ea1f",
        pattern: "(?m)^\\s*name\\s*:\\s*(?:\\\"(?P<double>[^\\\"]+)\\\"|'(?P<single>[^']+)')\\s*,?\\s*$",
        engine: "Rust regex",
        url: "https://github.com/Latias94/merman/blob/3a2adebf8a093e874e5995b444493a877b352127/crates/xtask/src/cmd/mermaid_reference.rs#L1229",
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
        index: 1698usize,
        id: "7e516ed423e739e4",
        pattern: "(?m)^version( |\\s*=\\s*)['\"](?P<version>[^'\"]+)['\"]$",
        engine: "Rust regex",
        url: "https://github.com/starship/starship/blob/0b48f454da65c147b360c3d7357d16412d00df4c/src/modules/package.rs#L186",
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
        index: 14680usize,
        id: "b7e1f1119fb4b4bb",
        pattern: "(?m)^###\\s+\\[([^\\]]+)\\]\\s+(user|assistant)\\s*$",
        engine: "Rust regex",
        url: "https://github.com/alexsbryan/commonwealth-ai/blob/1e7b66866296336a805f0089061f28eba333de25/corpus-engine/src/chunkers/threaded_turns.rs#L356",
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
        index: 1682usize,
        id: "3fc2d633b464122d",
        pattern: "(?m)^Release:\\s*([0-9]{8}-[0-9]{6})(?:\\s|$)",
        engine: "Rust regex",
        url: "https://github.com/facebook/buck2/blob/6200659522f23add84a9cd842e6689ba7556caca/app/buck2_client_ctx/src/daemon/client/connect/linux_unsandbox.rs#L72",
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
        index: 1681usize,
        id: "a5a97081ff521405",
        pattern: "(?m)^ID=(?:\"([^\"]*)\"|(.*))\\s*$",
        engine: "Rust regex",
        url: "https://github.com/PyO3/maturin/blob/479658ad9bce22c6e4955b2e47182111c166e37c/src/auditwheel/whichprovides.rs#L34",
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
        index: 14329usize,
        id: "f65364bd644d1484",
        pattern: "(?i)\\b(quý)\\s+(\\d{1,2}|IV|III|II|I)\\s*/\\s*(\\d{4})\\b",
        engine: "Rust regex",
        url: "https://github.com/pnnbao97/sea-g2p/blob/ee2e80b0ac47f1d9403f5c5fd88ecd6265e4e6b1/src/lang/vi/datestime.rs#L71",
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
        index: 14339usize,
        id: "7de02f633d26376c",
        pattern: "(?i)\\b(mùng|mồng)\\s+ngày\\s+(\\S+)",
        engine: "Rust regex",
        url: "https://github.com/pnnbao97/sea-g2p/blob/ee2e80b0ac47f1d9403f5c5fd88ecd6265e4e6b1/src/lang/vi/datestime.rs#L141",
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
        index: 14869usize,
        id: "24788a9c72d4b17b",
        pattern: "(?i)\\b((?:binding_token|access_token|token|code)=)([^\\s&\"'<>]+)",
        engine: "Rust regex",
        url: "https://github.com/alexj11324/Cordy/blob/9759f6284d713a1e68b83e6f71571376a4b8cd93/server-rs/crates/patchbay-wecom/src/trace.rs#L339",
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
        index: 14332usize,
        id: "64465b601fadd1f2",
        pattern: "(?i)\\b(\\d+)g\\s*(sáng|trưa|chiều|tối|khuya)\\b",
        engine: "Rust regex",
        url: "https://github.com/pnnbao97/sea-g2p/blob/ee2e80b0ac47f1d9403f5c5fd88ecd6265e4e6b1/src/lang/vi/datestime.rs#L88",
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
        index: 14783usize,
        id: "a74afe33e61f201c",
        pattern: "(?i)\\b(\\d{1,2})[:\\.](\\d{2})\\s*(?:(am|pm|a\\.m\\.|p\\.m\\.|malam|petang))",
        engine: "Rust regex",
        url: "https://github.com/Revolab-Sdn-Bhd/revo-norm/blob/7842f290a19ba3e0f35e8a8de40aad510454604d/revonorm-core/src/normalize.rs#L97",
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
        index: 14781usize,
        id: "bbea3c0e2c2351b7",
        pattern: "(?i)\\b(\\d{1,2})\\s*(am|pm|a\\.m\\.|p\\.m\\.|malam|petang|pagi|siang|tengah hari)\\b",
        engine: "Rust regex",
        url: "https://github.com/Revolab-Sdn-Bhd/revo-norm/blob/7842f290a19ba3e0f35e8a8de40aad510454604d/revonorm-core/src/normalize.rs#L91",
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
        index: 14633usize,
        id: "cf546d000c2c69c6",
        pattern: "(?i)\\b(feat|ft|prod|with)\\b.*",
        engine: "Rust regex",
        url: "https://github.com/twofolp/tucus-playes/blob/4229fa7b53a7f648418adc5487c7344326345de6/src-tauri/src/lib.rs#L1024",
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
        index: 14462usize,
        id: "7487b9212784b475",
        pattern: "(?i)\\b(error|exception|fail(?:ed|ure)?|fatal|critical|crash|panic)\\b",
        engine: "Rust regex",
        url: "https://github.com/diegonmarcos/cloud-u-containers/blob/df3825f078ebc0c0c3ff0747ec65d3afc00a716b/user-ai_my-ai-api/src/code/vendor/headroom/crates/headroom-core/src/transforms/diff_compressor.rs#L835",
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
        index: 14463usize,
        id: "40005f4fea892216",
        pattern: "(?i)\\b(important|note|todo|fixme|hack|xxx|bug|fix)\\b",
        engine: "Rust regex",
        url: "https://github.com/diegonmarcos/cloud-u-containers/blob/df3825f078ebc0c0c3ff0747ec65d3afc00a716b/user-ai_my-ai-api/src/code/vendor/headroom/crates/headroom-core/src/transforms/diff_compressor.rs#L837",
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
        index: 14095usize,
        id: "7c31f4780db1c5c5",
        pattern: "(?i)\\b(authorization|proxy-authorization)\\s*[:=]\\s*(bearer|basic)?\\s*[A-Za-z0-9._~+/=-]+",
        engine: "Rust regex",
        url: "https://github.com/unslothai/unsloth/blob/e1653bcd1da874466da48ee5360ff60fc10d7973/studio/src-tauri/src/diagnostics/redaction.rs#L127",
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
        index: 14096usize,
        id: "bb3c1ec2ad0f8f50",
        pattern: "(?i)\\b(cookie|set-cookie)\\s*[:=]\\s*[^\\r\\n]+",
        engine: "Rust regex",
        url: "https://github.com/unslothai/unsloth/blob/e1653bcd1da874466da48ee5360ff60fc10d7973/studio/src-tauri/src/diagnostics/redaction.rs#L132",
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
        index: 14097usize,
        id: "a314f8165b2b919b",
        pattern: "(?i)\\b(hf_[A-Za-z0-9]{16,}|github_pat_[A-Za-z0-9_]{20,}|ghp_[A-Za-z0-9]{20,}|sk-[A-Za-z0-9]{20,})\\b",
        engine: "Rust regex",
        url: "https://github.com/unslothai/unsloth/blob/e1653bcd1da874466da48ee5360ff60fc10d7973/studio/src-tauri/src/diagnostics/redaction.rs#L137",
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
        index: 14334usize,
        id: "b601a680b6ae2812",
        pattern: "(?i)\\b(từ|ngày|hôm)\\s+(\\d{1,2})/(\\d{1,2})\\s*(đến hết|đến|tới|-|–)\\s*(\\d{1,2})/(\\d{1,2})\\b",
        engine: "Rust regex",
        url: "https://github.com/pnnbao97/sea-g2p/blob/ee2e80b0ac47f1d9403f5c5fd88ecd6265e4e6b1/src/lang/vi/datestime.rs#L119",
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
        index: 14493usize,
        id: "319cd33c2ae3d85c",
        pattern: "(?i)\\b(short|shorts|mini|mini[\\s.\\-_]?episode|ova|special|specials|skit|sketch|chibi|micro|webisode|vignette|interlude)\\b",
        engine: "Rust regex",
        url: "https://github.com/harborstremio/harbor/blob/0117755855d3f43960bad3f9f62b69ef851d5991/harbor-core/src/trust.rs#L65",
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
        index: 14464usize,
        id: "cc4fd7469ae73a77",
        pattern: "(?i)\\b(security|auth|password|secret|token)\\b",
        engine: "Rust regex",
        url: "https://github.com/diegonmarcos/cloud-u-containers/blob/df3825f078ebc0c0c3ff0747ec65d3afc00a716b/user-ai_my-ai-api/src/code/vendor/headroom/crates/headroom-core/src/transforms/diff_compressor.rs#L838",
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
    fn setup_native_257ba9ee94cbfbea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_257BA9EE94CBFBEA,
        GROUP_NAME,
        "count_rust_desc_p_ur_ur_257ba9ee94cbfbea"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_257ba9ee94cbfbea)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_257ba9ee94cbfbea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_257ba9ee94cbfbea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_257ba9ee94cbfbea)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_257ba9ee94cbfbea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_257ba9ee94cbfbea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_257ba9ee94cbfbea)]
    #[bench::zero_run(args = (7usize), setup = setup_native_257ba9ee94cbfbea)]
    #[bench::space_run(args = (8usize), setup = setup_native_257ba9ee94cbfbea)]
    #[bench::newline_run(args = (9usize), setup = setup_native_257ba9ee94cbfbea)]
    #[bench::alternating(args = (10usize), setup = setup_native_257ba9ee94cbfbea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_257ba9ee94cbfbea)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_257ba9ee94cbfbea)]
    fn native_257ba9ee94cbfbea(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_257ba9ee94cbfbea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_257ba9ee94cbfbea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_257BA9EE94CBFBEA,
        GROUP_NAME,
        "count_rust_desc_p_ur_ur_257ba9ee94cbfbea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_257ba9ee94cbfbea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_257ba9ee94cbfbea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_257ba9ee94cbfbea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_257ba9ee94cbfbea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_257ba9ee94cbfbea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_257ba9ee94cbfbea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_257ba9ee94cbfbea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_257ba9ee94cbfbea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_257ba9ee94cbfbea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_257ba9ee94cbfbea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_257ba9ee94cbfbea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_257ba9ee94cbfbea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_257ba9ee94cbfbea)]
    fn reference_257ba9ee94cbfbea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_257ba9ee94cbfbea"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c857224fdfa06da7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C857224FDFA06DA7,
        GROUP_NAME,
        "count_rust_ios_d_d_p_c857224fdfa06da7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c857224fdfa06da7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c857224fdfa06da7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c857224fdfa06da7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c857224fdfa06da7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c857224fdfa06da7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c857224fdfa06da7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c857224fdfa06da7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c857224fdfa06da7)]
    #[bench::space_run(args = (8usize), setup = setup_native_c857224fdfa06da7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c857224fdfa06da7)]
    #[bench::alternating(args = (10usize), setup = setup_native_c857224fdfa06da7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c857224fdfa06da7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c857224fdfa06da7)]
    fn native_c857224fdfa06da7(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c857224fdfa06da7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c857224fdfa06da7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C857224FDFA06DA7,
        GROUP_NAME,
        "count_rust_ios_d_d_p_c857224fdfa06da7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c857224fdfa06da7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c857224fdfa06da7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c857224fdfa06da7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c857224fdfa06da7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c857224fdfa06da7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c857224fdfa06da7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c857224fdfa06da7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c857224fdfa06da7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c857224fdfa06da7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c857224fdfa06da7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c857224fdfa06da7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c857224fdfa06da7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c857224fdfa06da7)]
    fn reference_c857224fdfa06da7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c857224fdfa06da7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c114f8e2a5da7487(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C114F8E2A5DA7487,
        GROUP_NAME,
        "count_rust_i_s_amd_module_c114f8e2a5da7487"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c114f8e2a5da7487)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c114f8e2a5da7487)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c114f8e2a5da7487)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c114f8e2a5da7487)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c114f8e2a5da7487)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c114f8e2a5da7487)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c114f8e2a5da7487)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c114f8e2a5da7487)]
    #[bench::space_run(args = (8usize), setup = setup_native_c114f8e2a5da7487)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c114f8e2a5da7487)]
    #[bench::alternating(args = (10usize), setup = setup_native_c114f8e2a5da7487)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c114f8e2a5da7487)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c114f8e2a5da7487)]
    fn native_c114f8e2a5da7487(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c114f8e2a5da7487"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c114f8e2a5da7487(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C114F8E2A5DA7487,
        GROUP_NAME,
        "count_rust_i_s_amd_module_c114f8e2a5da7487"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c114f8e2a5da7487)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c114f8e2a5da7487)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c114f8e2a5da7487)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c114f8e2a5da7487)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c114f8e2a5da7487)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c114f8e2a5da7487)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c114f8e2a5da7487)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c114f8e2a5da7487)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c114f8e2a5da7487)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c114f8e2a5da7487)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c114f8e2a5da7487)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c114f8e2a5da7487)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c114f8e2a5da7487)]
    fn reference_c114f8e2a5da7487(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c114f8e2a5da7487"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3e00ac2c8a2ff615(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3E00AC2C8A2FF615,
        GROUP_NAME,
        "count_rust_s_reference_s_types_3e00ac2c8a2ff615"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3e00ac2c8a2ff615)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3e00ac2c8a2ff615)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3e00ac2c8a2ff615)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3e00ac2c8a2ff615)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3e00ac2c8a2ff615)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3e00ac2c8a2ff615)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3e00ac2c8a2ff615)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3e00ac2c8a2ff615)]
    #[bench::space_run(args = (8usize), setup = setup_native_3e00ac2c8a2ff615)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3e00ac2c8a2ff615)]
    #[bench::alternating(args = (10usize), setup = setup_native_3e00ac2c8a2ff615)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3e00ac2c8a2ff615)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3e00ac2c8a2ff615)]
    fn native_3e00ac2c8a2ff615(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3e00ac2c8a2ff615"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3e00ac2c8a2ff615(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3E00AC2C8A2FF615,
        GROUP_NAME,
        "count_rust_s_reference_s_types_3e00ac2c8a2ff615"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3e00ac2c8a2ff615)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3e00ac2c8a2ff615)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3e00ac2c8a2ff615)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3e00ac2c8a2ff615)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3e00ac2c8a2ff615)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3e00ac2c8a2ff615)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3e00ac2c8a2ff615)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3e00ac2c8a2ff615)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3e00ac2c8a2ff615)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3e00ac2c8a2ff615)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3e00ac2c8a2ff615)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3e00ac2c8a2ff615)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3e00ac2c8a2ff615)]
    fn reference_3e00ac2c8a2ff615(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3e00ac2c8a2ff615"
        );
        std::hint::black_box(result)
    }
    fn setup_native_03ae745cab9296fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_03AE745CAB9296FB,
        GROUP_NAME,
        "count_rust_wsl_exe_s_03ae745cab9296fb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_03ae745cab9296fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_03ae745cab9296fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_03ae745cab9296fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_03ae745cab9296fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_03ae745cab9296fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_03ae745cab9296fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_03ae745cab9296fb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_03ae745cab9296fb)]
    #[bench::space_run(args = (8usize), setup = setup_native_03ae745cab9296fb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_03ae745cab9296fb)]
    #[bench::alternating(args = (10usize), setup = setup_native_03ae745cab9296fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_03ae745cab9296fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_03ae745cab9296fb)]
    fn native_03ae745cab9296fb(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_03ae745cab9296fb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_03ae745cab9296fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_03AE745CAB9296FB,
        GROUP_NAME,
        "count_rust_wsl_exe_s_03ae745cab9296fb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_03ae745cab9296fb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_03ae745cab9296fb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_03ae745cab9296fb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_03ae745cab9296fb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_03ae745cab9296fb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_03ae745cab9296fb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_03ae745cab9296fb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_03ae745cab9296fb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_03ae745cab9296fb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_03ae745cab9296fb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_03ae745cab9296fb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_03ae745cab9296fb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_03ae745cab9296fb)]
    fn reference_03ae745cab9296fb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_03ae745cab9296fb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6473e3e5157c4c3b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6473E3E5157C4C3B,
        GROUP_NAME,
        "count_rust_s_automatic_aggressive_vacuu_6473e3e5157c4c3b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6473e3e5157c4c3b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6473e3e5157c4c3b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6473e3e5157c4c3b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6473e3e5157c4c3b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6473e3e5157c4c3b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6473e3e5157c4c3b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6473e3e5157c4c3b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6473e3e5157c4c3b)]
    #[bench::space_run(args = (8usize), setup = setup_native_6473e3e5157c4c3b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6473e3e5157c4c3b)]
    #[bench::alternating(args = (10usize), setup = setup_native_6473e3e5157c4c3b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6473e3e5157c4c3b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6473e3e5157c4c3b)]
    fn native_6473e3e5157c4c3b(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6473e3e5157c4c3b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6473e3e5157c4c3b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6473E3E5157C4C3B,
        GROUP_NAME,
        "count_rust_s_automatic_aggressive_vacuu_6473e3e5157c4c3b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6473e3e5157c4c3b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6473e3e5157c4c3b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6473e3e5157c4c3b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6473e3e5157c4c3b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6473e3e5157c4c3b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6473e3e5157c4c3b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6473e3e5157c4c3b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6473e3e5157c4c3b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6473e3e5157c4c3b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6473e3e5157c4c3b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6473e3e5157c4c3b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6473e3e5157c4c3b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6473e3e5157c4c3b)]
    fn reference_6473e3e5157c4c3b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6473e3e5157c4c3b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cbcb7fa05f03da67(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CBCB7FA05F03DA67,
        GROUP_NAME,
        "count_rust_d_s_translate_translate_cbcb7fa05f03da67"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cbcb7fa05f03da67)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cbcb7fa05f03da67)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cbcb7fa05f03da67)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cbcb7fa05f03da67)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cbcb7fa05f03da67)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cbcb7fa05f03da67)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cbcb7fa05f03da67)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cbcb7fa05f03da67)]
    #[bench::space_run(args = (8usize), setup = setup_native_cbcb7fa05f03da67)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cbcb7fa05f03da67)]
    #[bench::alternating(args = (10usize), setup = setup_native_cbcb7fa05f03da67)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cbcb7fa05f03da67)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cbcb7fa05f03da67)]
    fn native_cbcb7fa05f03da67(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cbcb7fa05f03da67"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cbcb7fa05f03da67(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CBCB7FA05F03DA67,
        GROUP_NAME,
        "count_rust_d_s_translate_translate_cbcb7fa05f03da67"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cbcb7fa05f03da67)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cbcb7fa05f03da67)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cbcb7fa05f03da67)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cbcb7fa05f03da67)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cbcb7fa05f03da67)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cbcb7fa05f03da67)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cbcb7fa05f03da67)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cbcb7fa05f03da67)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cbcb7fa05f03da67)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cbcb7fa05f03da67)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cbcb7fa05f03da67)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cbcb7fa05f03da67)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cbcb7fa05f03da67)]
    fn reference_cbcb7fa05f03da67(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cbcb7fa05f03da67"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2da9cd634344a0d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2DA9CD634344A0D4,
        GROUP_NAME,
        "count_rust_canceling_statement_autovacu_2da9cd634344a0d4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2da9cd634344a0d4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2da9cd634344a0d4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2da9cd634344a0d4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2da9cd634344a0d4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2da9cd634344a0d4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2da9cd634344a0d4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2da9cd634344a0d4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2da9cd634344a0d4)]
    #[bench::space_run(args = (8usize), setup = setup_native_2da9cd634344a0d4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2da9cd634344a0d4)]
    #[bench::alternating(args = (10usize), setup = setup_native_2da9cd634344a0d4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2da9cd634344a0d4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2da9cd634344a0d4)]
    fn native_2da9cd634344a0d4(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2da9cd634344a0d4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2da9cd634344a0d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2DA9CD634344A0D4,
        GROUP_NAME,
        "count_rust_canceling_statement_autovacu_2da9cd634344a0d4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2da9cd634344a0d4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2da9cd634344a0d4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2da9cd634344a0d4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2da9cd634344a0d4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2da9cd634344a0d4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2da9cd634344a0d4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2da9cd634344a0d4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2da9cd634344a0d4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2da9cd634344a0d4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2da9cd634344a0d4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2da9cd634344a0d4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2da9cd634344a0d4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2da9cd634344a0d4)]
    fn reference_2da9cd634344a0d4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2da9cd634344a0d4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_931050b16d99428d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_931050B16D99428D,
        GROUP_NAME,
        "count_rust_info_passed_failed_total_931050b16d99428d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_931050b16d99428d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_931050b16d99428d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_931050b16d99428d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_931050b16d99428d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_931050b16d99428d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_931050b16d99428d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_931050b16d99428d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_931050b16d99428d)]
    #[bench::space_run(args = (8usize), setup = setup_native_931050b16d99428d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_931050b16d99428d)]
    #[bench::alternating(args = (10usize), setup = setup_native_931050b16d99428d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_931050b16d99428d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_931050b16d99428d)]
    fn native_931050b16d99428d(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_931050b16d99428d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_931050b16d99428d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_931050B16D99428D,
        GROUP_NAME,
        "count_rust_info_passed_failed_total_931050b16d99428d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_931050b16d99428d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_931050b16d99428d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_931050b16d99428d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_931050b16d99428d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_931050b16d99428d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_931050b16d99428d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_931050b16d99428d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_931050b16d99428d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_931050b16d99428d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_931050b16d99428d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_931050b16d99428d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_931050b16d99428d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_931050b16d99428d)]
    fn reference_931050b16d99428d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_931050b16d99428d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_58a3008a9f2f72f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_58A3008A9F2F72F3,
        GROUP_NAME,
        "count_rust_i_article_aside_blockquote_58a3008a9f2f72f3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_58a3008a9f2f72f3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_58a3008a9f2f72f3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_58a3008a9f2f72f3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_58a3008a9f2f72f3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_58a3008a9f2f72f3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_58a3008a9f2f72f3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_58a3008a9f2f72f3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_58a3008a9f2f72f3)]
    #[bench::space_run(args = (8usize), setup = setup_native_58a3008a9f2f72f3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_58a3008a9f2f72f3)]
    #[bench::alternating(args = (10usize), setup = setup_native_58a3008a9f2f72f3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_58a3008a9f2f72f3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_58a3008a9f2f72f3)]
    fn native_58a3008a9f2f72f3(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_58a3008a9f2f72f3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_58a3008a9f2f72f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_58A3008A9F2F72F3,
        GROUP_NAME,
        "count_rust_i_article_aside_blockquote_58a3008a9f2f72f3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_58a3008a9f2f72f3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_58a3008a9f2f72f3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_58a3008a9f2f72f3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_58a3008a9f2f72f3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_58a3008a9f2f72f3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_58a3008a9f2f72f3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_58a3008a9f2f72f3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_58a3008a9f2f72f3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_58a3008a9f2f72f3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_58a3008a9f2f72f3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_58a3008a9f2f72f3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_58a3008a9f2f72f3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_58a3008a9f2f72f3)]
    fn reference_58a3008a9f2f72f3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_58a3008a9f2f72f3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_49b56ecf11988c61(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_49B56ECF11988C61,
        GROUP_NAME,
        "count_rust_s_d_s_49b56ecf11988c61"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_49b56ecf11988c61)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_49b56ecf11988c61)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_49b56ecf11988c61)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_49b56ecf11988c61)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_49b56ecf11988c61)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_49b56ecf11988c61)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_49b56ecf11988c61)]
    #[bench::zero_run(args = (7usize), setup = setup_native_49b56ecf11988c61)]
    #[bench::space_run(args = (8usize), setup = setup_native_49b56ecf11988c61)]
    #[bench::newline_run(args = (9usize), setup = setup_native_49b56ecf11988c61)]
    #[bench::alternating(args = (10usize), setup = setup_native_49b56ecf11988c61)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_49b56ecf11988c61)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_49b56ecf11988c61)]
    fn native_49b56ecf11988c61(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_49b56ecf11988c61"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_49b56ecf11988c61(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_49B56ECF11988C61,
        GROUP_NAME,
        "count_rust_s_d_s_49b56ecf11988c61"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_49b56ecf11988c61)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_49b56ecf11988c61)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_49b56ecf11988c61)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_49b56ecf11988c61)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_49b56ecf11988c61)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_49b56ecf11988c61)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_49b56ecf11988c61)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_49b56ecf11988c61)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_49b56ecf11988c61)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_49b56ecf11988c61)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_49b56ecf11988c61)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_49b56ecf11988c61)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_49b56ecf11988c61)]
    fn reference_49b56ecf11988c61(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_49b56ecf11988c61"
        );
        std::hint::black_box(result)
    }
    fn setup_native_68d29e270037d7ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_68D29E270037D7AE, GROUP_NAME, "count_rust_s_68d29e270037d7ae")]
    #[bench::empty(args = (0usize), setup = setup_native_68d29e270037d7ae)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_68d29e270037d7ae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_68d29e270037d7ae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_68d29e270037d7ae)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_68d29e270037d7ae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_68d29e270037d7ae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_68d29e270037d7ae)]
    #[bench::zero_run(args = (7usize), setup = setup_native_68d29e270037d7ae)]
    #[bench::space_run(args = (8usize), setup = setup_native_68d29e270037d7ae)]
    #[bench::newline_run(args = (9usize), setup = setup_native_68d29e270037d7ae)]
    #[bench::alternating(args = (10usize), setup = setup_native_68d29e270037d7ae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_68d29e270037d7ae)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_68d29e270037d7ae)]
    fn native_68d29e270037d7ae(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_68d29e270037d7ae"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_68d29e270037d7ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_68D29E270037D7AE,
        GROUP_NAME,
        "count_rust_s_68d29e270037d7ae"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_68d29e270037d7ae)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_68d29e270037d7ae)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_68d29e270037d7ae)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_68d29e270037d7ae)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_68d29e270037d7ae)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_68d29e270037d7ae)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_68d29e270037d7ae)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_68d29e270037d7ae)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_68d29e270037d7ae)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_68d29e270037d7ae)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_68d29e270037d7ae)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_68d29e270037d7ae)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_68d29e270037d7ae)]
    fn reference_68d29e270037d7ae(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_68d29e270037d7ae"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b7acbecf9fa0ea1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B7ACBECF9FA0EA1F,
        GROUP_NAME,
        "count_rust_m_s_name_s_b7acbecf9fa0ea1f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b7acbecf9fa0ea1f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b7acbecf9fa0ea1f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b7acbecf9fa0ea1f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b7acbecf9fa0ea1f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b7acbecf9fa0ea1f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b7acbecf9fa0ea1f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b7acbecf9fa0ea1f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b7acbecf9fa0ea1f)]
    #[bench::space_run(args = (8usize), setup = setup_native_b7acbecf9fa0ea1f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b7acbecf9fa0ea1f)]
    #[bench::alternating(args = (10usize), setup = setup_native_b7acbecf9fa0ea1f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b7acbecf9fa0ea1f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b7acbecf9fa0ea1f)]
    fn native_b7acbecf9fa0ea1f(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b7acbecf9fa0ea1f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b7acbecf9fa0ea1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B7ACBECF9FA0EA1F,
        GROUP_NAME,
        "count_rust_m_s_name_s_b7acbecf9fa0ea1f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b7acbecf9fa0ea1f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b7acbecf9fa0ea1f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b7acbecf9fa0ea1f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b7acbecf9fa0ea1f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b7acbecf9fa0ea1f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b7acbecf9fa0ea1f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b7acbecf9fa0ea1f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b7acbecf9fa0ea1f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b7acbecf9fa0ea1f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b7acbecf9fa0ea1f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b7acbecf9fa0ea1f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b7acbecf9fa0ea1f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b7acbecf9fa0ea1f)]
    fn reference_b7acbecf9fa0ea1f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b7acbecf9fa0ea1f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7e516ed423e739e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7E516ED423E739E4,
        GROUP_NAME,
        "count_rust_m_version_s_s_7e516ed423e739e4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7e516ed423e739e4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7e516ed423e739e4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7e516ed423e739e4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7e516ed423e739e4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7e516ed423e739e4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7e516ed423e739e4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7e516ed423e739e4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7e516ed423e739e4)]
    #[bench::space_run(args = (8usize), setup = setup_native_7e516ed423e739e4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7e516ed423e739e4)]
    #[bench::alternating(args = (10usize), setup = setup_native_7e516ed423e739e4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7e516ed423e739e4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7e516ed423e739e4)]
    fn native_7e516ed423e739e4(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7e516ed423e739e4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7e516ed423e739e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7E516ED423E739E4,
        GROUP_NAME,
        "count_rust_m_version_s_s_7e516ed423e739e4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7e516ed423e739e4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7e516ed423e739e4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7e516ed423e739e4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7e516ed423e739e4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7e516ed423e739e4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7e516ed423e739e4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7e516ed423e739e4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7e516ed423e739e4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7e516ed423e739e4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7e516ed423e739e4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7e516ed423e739e4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7e516ed423e739e4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7e516ed423e739e4)]
    fn reference_7e516ed423e739e4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7e516ed423e739e4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b7e1f1119fb4b4bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B7E1F1119FB4B4BB,
        GROUP_NAME,
        "count_rust_m_s_s_user_b7e1f1119fb4b4bb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b7e1f1119fb4b4bb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b7e1f1119fb4b4bb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b7e1f1119fb4b4bb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b7e1f1119fb4b4bb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b7e1f1119fb4b4bb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b7e1f1119fb4b4bb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b7e1f1119fb4b4bb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b7e1f1119fb4b4bb)]
    #[bench::space_run(args = (8usize), setup = setup_native_b7e1f1119fb4b4bb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b7e1f1119fb4b4bb)]
    #[bench::alternating(args = (10usize), setup = setup_native_b7e1f1119fb4b4bb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b7e1f1119fb4b4bb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b7e1f1119fb4b4bb)]
    fn native_b7e1f1119fb4b4bb(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b7e1f1119fb4b4bb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b7e1f1119fb4b4bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B7E1F1119FB4B4BB,
        GROUP_NAME,
        "count_rust_m_s_s_user_b7e1f1119fb4b4bb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b7e1f1119fb4b4bb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b7e1f1119fb4b4bb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b7e1f1119fb4b4bb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b7e1f1119fb4b4bb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b7e1f1119fb4b4bb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b7e1f1119fb4b4bb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b7e1f1119fb4b4bb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b7e1f1119fb4b4bb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b7e1f1119fb4b4bb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b7e1f1119fb4b4bb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b7e1f1119fb4b4bb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b7e1f1119fb4b4bb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b7e1f1119fb4b4bb)]
    fn reference_b7e1f1119fb4b4bb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b7e1f1119fb4b4bb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3fc2d633b464122d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3FC2D633B464122D,
        GROUP_NAME,
        "count_rust_m_release_s_0_3fc2d633b464122d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3fc2d633b464122d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3fc2d633b464122d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3fc2d633b464122d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3fc2d633b464122d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3fc2d633b464122d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3fc2d633b464122d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3fc2d633b464122d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3fc2d633b464122d)]
    #[bench::space_run(args = (8usize), setup = setup_native_3fc2d633b464122d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3fc2d633b464122d)]
    #[bench::alternating(args = (10usize), setup = setup_native_3fc2d633b464122d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3fc2d633b464122d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3fc2d633b464122d)]
    fn native_3fc2d633b464122d(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3fc2d633b464122d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3fc2d633b464122d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3FC2D633B464122D,
        GROUP_NAME,
        "count_rust_m_release_s_0_3fc2d633b464122d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3fc2d633b464122d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3fc2d633b464122d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3fc2d633b464122d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3fc2d633b464122d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3fc2d633b464122d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3fc2d633b464122d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3fc2d633b464122d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3fc2d633b464122d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3fc2d633b464122d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3fc2d633b464122d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3fc2d633b464122d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3fc2d633b464122d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3fc2d633b464122d)]
    fn reference_3fc2d633b464122d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3fc2d633b464122d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a5a97081ff521405(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A5A97081FF521405,
        GROUP_NAME,
        "count_rust_m_id_s_a5a97081ff521405"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a5a97081ff521405)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a5a97081ff521405)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a5a97081ff521405)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a5a97081ff521405)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a5a97081ff521405)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a5a97081ff521405)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a5a97081ff521405)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a5a97081ff521405)]
    #[bench::space_run(args = (8usize), setup = setup_native_a5a97081ff521405)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a5a97081ff521405)]
    #[bench::alternating(args = (10usize), setup = setup_native_a5a97081ff521405)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a5a97081ff521405)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a5a97081ff521405)]
    fn native_a5a97081ff521405(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a5a97081ff521405"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a5a97081ff521405(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A5A97081FF521405,
        GROUP_NAME,
        "count_rust_m_id_s_a5a97081ff521405"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a5a97081ff521405)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a5a97081ff521405)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a5a97081ff521405)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a5a97081ff521405)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a5a97081ff521405)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a5a97081ff521405)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a5a97081ff521405)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a5a97081ff521405)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a5a97081ff521405)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a5a97081ff521405)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a5a97081ff521405)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a5a97081ff521405)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a5a97081ff521405)]
    fn reference_a5a97081ff521405(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a5a97081ff521405"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f65364bd644d1484(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F65364BD644D1484,
        GROUP_NAME,
        "count_rust_i_b_qu_s_f65364bd644d1484"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f65364bd644d1484)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f65364bd644d1484)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f65364bd644d1484)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f65364bd644d1484)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f65364bd644d1484)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f65364bd644d1484)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f65364bd644d1484)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f65364bd644d1484)]
    #[bench::space_run(args = (8usize), setup = setup_native_f65364bd644d1484)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f65364bd644d1484)]
    #[bench::alternating(args = (10usize), setup = setup_native_f65364bd644d1484)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f65364bd644d1484)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f65364bd644d1484)]
    fn native_f65364bd644d1484(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f65364bd644d1484"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f65364bd644d1484(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F65364BD644D1484,
        GROUP_NAME,
        "count_rust_i_b_qu_s_f65364bd644d1484"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f65364bd644d1484)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f65364bd644d1484)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f65364bd644d1484)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f65364bd644d1484)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f65364bd644d1484)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f65364bd644d1484)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f65364bd644d1484)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f65364bd644d1484)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f65364bd644d1484)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f65364bd644d1484)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f65364bd644d1484)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f65364bd644d1484)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f65364bd644d1484)]
    fn reference_f65364bd644d1484(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f65364bd644d1484"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7de02f633d26376c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7DE02F633D26376C,
        GROUP_NAME,
        "count_rust_i_b_m_ng_7de02f633d26376c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7de02f633d26376c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7de02f633d26376c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7de02f633d26376c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7de02f633d26376c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7de02f633d26376c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7de02f633d26376c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7de02f633d26376c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7de02f633d26376c)]
    #[bench::space_run(args = (8usize), setup = setup_native_7de02f633d26376c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7de02f633d26376c)]
    #[bench::alternating(args = (10usize), setup = setup_native_7de02f633d26376c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7de02f633d26376c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7de02f633d26376c)]
    fn native_7de02f633d26376c(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7de02f633d26376c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7de02f633d26376c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7DE02F633D26376C,
        GROUP_NAME,
        "count_rust_i_b_m_ng_7de02f633d26376c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7de02f633d26376c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7de02f633d26376c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7de02f633d26376c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7de02f633d26376c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7de02f633d26376c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7de02f633d26376c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7de02f633d26376c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7de02f633d26376c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7de02f633d26376c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7de02f633d26376c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7de02f633d26376c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7de02f633d26376c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7de02f633d26376c)]
    fn reference_7de02f633d26376c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7de02f633d26376c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_24788a9c72d4b17b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_24788A9C72D4B17B,
        GROUP_NAME,
        "count_rust_i_b_binding_token_24788a9c72d4b17b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_24788a9c72d4b17b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_24788a9c72d4b17b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_24788a9c72d4b17b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_24788a9c72d4b17b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_24788a9c72d4b17b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_24788a9c72d4b17b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_24788a9c72d4b17b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_24788a9c72d4b17b)]
    #[bench::space_run(args = (8usize), setup = setup_native_24788a9c72d4b17b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_24788a9c72d4b17b)]
    #[bench::alternating(args = (10usize), setup = setup_native_24788a9c72d4b17b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_24788a9c72d4b17b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_24788a9c72d4b17b)]
    fn native_24788a9c72d4b17b(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_24788a9c72d4b17b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_24788a9c72d4b17b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_24788A9C72D4B17B,
        GROUP_NAME,
        "count_rust_i_b_binding_token_24788a9c72d4b17b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_24788a9c72d4b17b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_24788a9c72d4b17b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_24788a9c72d4b17b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_24788a9c72d4b17b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_24788a9c72d4b17b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_24788a9c72d4b17b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_24788a9c72d4b17b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_24788a9c72d4b17b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_24788a9c72d4b17b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_24788a9c72d4b17b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_24788a9c72d4b17b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_24788a9c72d4b17b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_24788a9c72d4b17b)]
    fn reference_24788a9c72d4b17b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_24788a9c72d4b17b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_64465b601fadd1f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_64465B601FADD1F2,
        GROUP_NAME,
        "count_rust_i_b_d_g_64465b601fadd1f2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_64465b601fadd1f2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_64465b601fadd1f2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_64465b601fadd1f2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_64465b601fadd1f2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_64465b601fadd1f2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_64465b601fadd1f2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_64465b601fadd1f2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_64465b601fadd1f2)]
    #[bench::space_run(args = (8usize), setup = setup_native_64465b601fadd1f2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_64465b601fadd1f2)]
    #[bench::alternating(args = (10usize), setup = setup_native_64465b601fadd1f2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_64465b601fadd1f2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_64465b601fadd1f2)]
    fn native_64465b601fadd1f2(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_64465b601fadd1f2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_64465b601fadd1f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_64465B601FADD1F2,
        GROUP_NAME,
        "count_rust_i_b_d_g_64465b601fadd1f2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_64465b601fadd1f2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_64465b601fadd1f2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_64465b601fadd1f2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_64465b601fadd1f2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_64465b601fadd1f2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_64465b601fadd1f2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_64465b601fadd1f2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_64465b601fadd1f2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_64465b601fadd1f2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_64465b601fadd1f2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_64465b601fadd1f2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_64465b601fadd1f2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_64465b601fadd1f2)]
    fn reference_64465b601fadd1f2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_64465b601fadd1f2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a74afe33e61f201c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A74AFE33E61F201C,
        GROUP_NAME,
        "count_rust_i_b_d_1_a74afe33e61f201c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a74afe33e61f201c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a74afe33e61f201c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a74afe33e61f201c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a74afe33e61f201c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a74afe33e61f201c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a74afe33e61f201c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a74afe33e61f201c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a74afe33e61f201c)]
    #[bench::space_run(args = (8usize), setup = setup_native_a74afe33e61f201c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a74afe33e61f201c)]
    #[bench::alternating(args = (10usize), setup = setup_native_a74afe33e61f201c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a74afe33e61f201c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a74afe33e61f201c)]
    fn native_a74afe33e61f201c(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a74afe33e61f201c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a74afe33e61f201c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A74AFE33E61F201C,
        GROUP_NAME,
        "count_rust_i_b_d_1_a74afe33e61f201c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a74afe33e61f201c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a74afe33e61f201c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a74afe33e61f201c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a74afe33e61f201c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a74afe33e61f201c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a74afe33e61f201c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a74afe33e61f201c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a74afe33e61f201c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a74afe33e61f201c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a74afe33e61f201c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a74afe33e61f201c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a74afe33e61f201c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a74afe33e61f201c)]
    fn reference_a74afe33e61f201c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a74afe33e61f201c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bbea3c0e2c2351b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BBEA3C0E2C2351B7,
        GROUP_NAME,
        "count_rust_i_b_d_1_bbea3c0e2c2351b7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bbea3c0e2c2351b7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bbea3c0e2c2351b7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bbea3c0e2c2351b7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bbea3c0e2c2351b7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bbea3c0e2c2351b7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bbea3c0e2c2351b7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bbea3c0e2c2351b7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bbea3c0e2c2351b7)]
    #[bench::space_run(args = (8usize), setup = setup_native_bbea3c0e2c2351b7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bbea3c0e2c2351b7)]
    #[bench::alternating(args = (10usize), setup = setup_native_bbea3c0e2c2351b7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bbea3c0e2c2351b7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bbea3c0e2c2351b7)]
    fn native_bbea3c0e2c2351b7(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bbea3c0e2c2351b7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bbea3c0e2c2351b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BBEA3C0E2C2351B7,
        GROUP_NAME,
        "count_rust_i_b_d_1_bbea3c0e2c2351b7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bbea3c0e2c2351b7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bbea3c0e2c2351b7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bbea3c0e2c2351b7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bbea3c0e2c2351b7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bbea3c0e2c2351b7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bbea3c0e2c2351b7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bbea3c0e2c2351b7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bbea3c0e2c2351b7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bbea3c0e2c2351b7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bbea3c0e2c2351b7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bbea3c0e2c2351b7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bbea3c0e2c2351b7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bbea3c0e2c2351b7)]
    fn reference_bbea3c0e2c2351b7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bbea3c0e2c2351b7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cf546d000c2c69c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CF546D000C2C69C6,
        GROUP_NAME,
        "count_rust_i_b_feat_ft_cf546d000c2c69c6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cf546d000c2c69c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cf546d000c2c69c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cf546d000c2c69c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cf546d000c2c69c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cf546d000c2c69c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cf546d000c2c69c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cf546d000c2c69c6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cf546d000c2c69c6)]
    #[bench::space_run(args = (8usize), setup = setup_native_cf546d000c2c69c6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cf546d000c2c69c6)]
    #[bench::alternating(args = (10usize), setup = setup_native_cf546d000c2c69c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cf546d000c2c69c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cf546d000c2c69c6)]
    fn native_cf546d000c2c69c6(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cf546d000c2c69c6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cf546d000c2c69c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CF546D000C2C69C6,
        GROUP_NAME,
        "count_rust_i_b_feat_ft_cf546d000c2c69c6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cf546d000c2c69c6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cf546d000c2c69c6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cf546d000c2c69c6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cf546d000c2c69c6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cf546d000c2c69c6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cf546d000c2c69c6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cf546d000c2c69c6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cf546d000c2c69c6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cf546d000c2c69c6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cf546d000c2c69c6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cf546d000c2c69c6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cf546d000c2c69c6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cf546d000c2c69c6)]
    fn reference_cf546d000c2c69c6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cf546d000c2c69c6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7487b9212784b475(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7487B9212784B475,
        GROUP_NAME,
        "count_rust_i_b_error_exception_7487b9212784b475"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7487b9212784b475)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7487b9212784b475)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7487b9212784b475)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7487b9212784b475)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7487b9212784b475)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7487b9212784b475)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7487b9212784b475)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7487b9212784b475)]
    #[bench::space_run(args = (8usize), setup = setup_native_7487b9212784b475)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7487b9212784b475)]
    #[bench::alternating(args = (10usize), setup = setup_native_7487b9212784b475)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7487b9212784b475)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7487b9212784b475)]
    fn native_7487b9212784b475(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7487b9212784b475"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7487b9212784b475(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7487B9212784B475,
        GROUP_NAME,
        "count_rust_i_b_error_exception_7487b9212784b475"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7487b9212784b475)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7487b9212784b475)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7487b9212784b475)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7487b9212784b475)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7487b9212784b475)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7487b9212784b475)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7487b9212784b475)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7487b9212784b475)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7487b9212784b475)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7487b9212784b475)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7487b9212784b475)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7487b9212784b475)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7487b9212784b475)]
    fn reference_7487b9212784b475(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7487b9212784b475"
        );
        std::hint::black_box(result)
    }
    fn setup_native_40005f4fea892216(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_40005F4FEA892216,
        GROUP_NAME,
        "count_rust_i_b_important_note_40005f4fea892216"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_40005f4fea892216)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_40005f4fea892216)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_40005f4fea892216)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_40005f4fea892216)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_40005f4fea892216)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_40005f4fea892216)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_40005f4fea892216)]
    #[bench::zero_run(args = (7usize), setup = setup_native_40005f4fea892216)]
    #[bench::space_run(args = (8usize), setup = setup_native_40005f4fea892216)]
    #[bench::newline_run(args = (9usize), setup = setup_native_40005f4fea892216)]
    #[bench::alternating(args = (10usize), setup = setup_native_40005f4fea892216)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_40005f4fea892216)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_40005f4fea892216)]
    fn native_40005f4fea892216(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_40005f4fea892216"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_40005f4fea892216(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_40005F4FEA892216,
        GROUP_NAME,
        "count_rust_i_b_important_note_40005f4fea892216"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_40005f4fea892216)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_40005f4fea892216)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_40005f4fea892216)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_40005f4fea892216)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_40005f4fea892216)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_40005f4fea892216)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_40005f4fea892216)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_40005f4fea892216)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_40005f4fea892216)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_40005f4fea892216)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_40005f4fea892216)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_40005f4fea892216)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_40005f4fea892216)]
    fn reference_40005f4fea892216(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_40005f4fea892216"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7c31f4780db1c5c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7C31F4780DB1C5C5,
        GROUP_NAME,
        "count_rust_i_b_authorization_proxy_7c31f4780db1c5c5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7c31f4780db1c5c5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7c31f4780db1c5c5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7c31f4780db1c5c5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7c31f4780db1c5c5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7c31f4780db1c5c5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7c31f4780db1c5c5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7c31f4780db1c5c5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7c31f4780db1c5c5)]
    #[bench::space_run(args = (8usize), setup = setup_native_7c31f4780db1c5c5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7c31f4780db1c5c5)]
    #[bench::alternating(args = (10usize), setup = setup_native_7c31f4780db1c5c5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7c31f4780db1c5c5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7c31f4780db1c5c5)]
    fn native_7c31f4780db1c5c5(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7c31f4780db1c5c5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7c31f4780db1c5c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7C31F4780DB1C5C5,
        GROUP_NAME,
        "count_rust_i_b_authorization_proxy_7c31f4780db1c5c5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7c31f4780db1c5c5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7c31f4780db1c5c5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7c31f4780db1c5c5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7c31f4780db1c5c5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7c31f4780db1c5c5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7c31f4780db1c5c5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7c31f4780db1c5c5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7c31f4780db1c5c5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7c31f4780db1c5c5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7c31f4780db1c5c5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7c31f4780db1c5c5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7c31f4780db1c5c5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7c31f4780db1c5c5)]
    fn reference_7c31f4780db1c5c5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7c31f4780db1c5c5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bb3c1ec2ad0f8f50(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BB3C1EC2AD0F8F50,
        GROUP_NAME,
        "count_rust_i_b_cookie_set_bb3c1ec2ad0f8f50"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bb3c1ec2ad0f8f50)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bb3c1ec2ad0f8f50)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bb3c1ec2ad0f8f50)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bb3c1ec2ad0f8f50)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bb3c1ec2ad0f8f50)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bb3c1ec2ad0f8f50)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bb3c1ec2ad0f8f50)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bb3c1ec2ad0f8f50)]
    #[bench::space_run(args = (8usize), setup = setup_native_bb3c1ec2ad0f8f50)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bb3c1ec2ad0f8f50)]
    #[bench::alternating(args = (10usize), setup = setup_native_bb3c1ec2ad0f8f50)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bb3c1ec2ad0f8f50)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bb3c1ec2ad0f8f50)]
    fn native_bb3c1ec2ad0f8f50(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bb3c1ec2ad0f8f50"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bb3c1ec2ad0f8f50(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BB3C1EC2AD0F8F50,
        GROUP_NAME,
        "count_rust_i_b_cookie_set_bb3c1ec2ad0f8f50"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bb3c1ec2ad0f8f50)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bb3c1ec2ad0f8f50)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bb3c1ec2ad0f8f50)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bb3c1ec2ad0f8f50)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bb3c1ec2ad0f8f50)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bb3c1ec2ad0f8f50)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bb3c1ec2ad0f8f50)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bb3c1ec2ad0f8f50)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bb3c1ec2ad0f8f50)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bb3c1ec2ad0f8f50)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bb3c1ec2ad0f8f50)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bb3c1ec2ad0f8f50)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bb3c1ec2ad0f8f50)]
    fn reference_bb3c1ec2ad0f8f50(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bb3c1ec2ad0f8f50"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a314f8165b2b919b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A314F8165B2B919B,
        GROUP_NAME,
        "count_rust_i_b_hf_a_a314f8165b2b919b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a314f8165b2b919b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a314f8165b2b919b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a314f8165b2b919b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a314f8165b2b919b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a314f8165b2b919b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a314f8165b2b919b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a314f8165b2b919b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a314f8165b2b919b)]
    #[bench::space_run(args = (8usize), setup = setup_native_a314f8165b2b919b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a314f8165b2b919b)]
    #[bench::alternating(args = (10usize), setup = setup_native_a314f8165b2b919b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a314f8165b2b919b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a314f8165b2b919b)]
    fn native_a314f8165b2b919b(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a314f8165b2b919b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a314f8165b2b919b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A314F8165B2B919B,
        GROUP_NAME,
        "count_rust_i_b_hf_a_a314f8165b2b919b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a314f8165b2b919b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a314f8165b2b919b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a314f8165b2b919b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a314f8165b2b919b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a314f8165b2b919b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a314f8165b2b919b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a314f8165b2b919b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a314f8165b2b919b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a314f8165b2b919b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a314f8165b2b919b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a314f8165b2b919b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a314f8165b2b919b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a314f8165b2b919b)]
    fn reference_a314f8165b2b919b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a314f8165b2b919b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b601a680b6ae2812(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B601A680B6AE2812,
        GROUP_NAME,
        "count_rust_i_b_t_ng_b601a680b6ae2812"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b601a680b6ae2812)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b601a680b6ae2812)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b601a680b6ae2812)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b601a680b6ae2812)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b601a680b6ae2812)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b601a680b6ae2812)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b601a680b6ae2812)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b601a680b6ae2812)]
    #[bench::space_run(args = (8usize), setup = setup_native_b601a680b6ae2812)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b601a680b6ae2812)]
    #[bench::alternating(args = (10usize), setup = setup_native_b601a680b6ae2812)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b601a680b6ae2812)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b601a680b6ae2812)]
    fn native_b601a680b6ae2812(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b601a680b6ae2812"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b601a680b6ae2812(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B601A680B6AE2812,
        GROUP_NAME,
        "count_rust_i_b_t_ng_b601a680b6ae2812"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b601a680b6ae2812)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b601a680b6ae2812)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b601a680b6ae2812)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b601a680b6ae2812)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b601a680b6ae2812)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b601a680b6ae2812)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b601a680b6ae2812)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b601a680b6ae2812)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b601a680b6ae2812)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b601a680b6ae2812)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b601a680b6ae2812)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b601a680b6ae2812)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b601a680b6ae2812)]
    fn reference_b601a680b6ae2812(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b601a680b6ae2812"
        );
        std::hint::black_box(result)
    }
    fn setup_native_319cd33c2ae3d85c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_319CD33C2AE3D85C,
        GROUP_NAME,
        "count_rust_i_b_short_shorts_319cd33c2ae3d85c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_319cd33c2ae3d85c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_319cd33c2ae3d85c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_319cd33c2ae3d85c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_319cd33c2ae3d85c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_319cd33c2ae3d85c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_319cd33c2ae3d85c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_319cd33c2ae3d85c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_319cd33c2ae3d85c)]
    #[bench::space_run(args = (8usize), setup = setup_native_319cd33c2ae3d85c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_319cd33c2ae3d85c)]
    #[bench::alternating(args = (10usize), setup = setup_native_319cd33c2ae3d85c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_319cd33c2ae3d85c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_319cd33c2ae3d85c)]
    fn native_319cd33c2ae3d85c(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_319cd33c2ae3d85c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_319cd33c2ae3d85c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_319CD33C2AE3D85C,
        GROUP_NAME,
        "count_rust_i_b_short_shorts_319cd33c2ae3d85c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_319cd33c2ae3d85c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_319cd33c2ae3d85c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_319cd33c2ae3d85c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_319cd33c2ae3d85c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_319cd33c2ae3d85c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_319cd33c2ae3d85c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_319cd33c2ae3d85c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_319cd33c2ae3d85c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_319cd33c2ae3d85c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_319cd33c2ae3d85c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_319cd33c2ae3d85c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_319cd33c2ae3d85c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_319cd33c2ae3d85c)]
    fn reference_319cd33c2ae3d85c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_319cd33c2ae3d85c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cc4fd7469ae73a77(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CC4FD7469AE73A77,
        GROUP_NAME,
        "count_rust_i_b_security_auth_cc4fd7469ae73a77"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cc4fd7469ae73a77)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cc4fd7469ae73a77)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cc4fd7469ae73a77)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cc4fd7469ae73a77)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cc4fd7469ae73a77)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cc4fd7469ae73a77)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cc4fd7469ae73a77)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cc4fd7469ae73a77)]
    #[bench::space_run(args = (8usize), setup = setup_native_cc4fd7469ae73a77)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cc4fd7469ae73a77)]
    #[bench::alternating(args = (10usize), setup = setup_native_cc4fd7469ae73a77)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cc4fd7469ae73a77)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cc4fd7469ae73a77)]
    fn native_cc4fd7469ae73a77(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cc4fd7469ae73a77"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cc4fd7469ae73a77(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CC4FD7469AE73A77,
        GROUP_NAME,
        "count_rust_i_b_security_auth_cc4fd7469ae73a77"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cc4fd7469ae73a77)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cc4fd7469ae73a77)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cc4fd7469ae73a77)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cc4fd7469ae73a77)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cc4fd7469ae73a77)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cc4fd7469ae73a77)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cc4fd7469ae73a77)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cc4fd7469ae73a77)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cc4fd7469ae73a77)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cc4fd7469ae73a77)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cc4fd7469ae73a77)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cc4fd7469ae73a77)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cc4fd7469ae73a77)]
    fn reference_cc4fd7469ae73a77(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cc4fd7469ae73a77"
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
                criterion::BenchmarkId::new(NATIVE_257BA9EE94CBFBEA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_257ba9ee94cbfbea(regime);
                    bencher.iter(|| native_257ba9ee94cbfbea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_257BA9EE94CBFBEA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_257ba9ee94cbfbea(regime);
                    bencher.iter(|| reference_257ba9ee94cbfbea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C857224FDFA06DA7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c857224fdfa06da7(regime);
                    bencher.iter(|| native_c857224fdfa06da7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C857224FDFA06DA7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c857224fdfa06da7(regime);
                    bencher.iter(|| reference_c857224fdfa06da7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C114F8E2A5DA7487.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c114f8e2a5da7487(regime);
                    bencher.iter(|| native_c114f8e2a5da7487(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C114F8E2A5DA7487.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c114f8e2a5da7487(regime);
                    bencher.iter(|| reference_c114f8e2a5da7487(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3E00AC2C8A2FF615.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3e00ac2c8a2ff615(regime);
                    bencher.iter(|| native_3e00ac2c8a2ff615(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3E00AC2C8A2FF615.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3e00ac2c8a2ff615(regime);
                    bencher.iter(|| reference_3e00ac2c8a2ff615(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_03AE745CAB9296FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_03ae745cab9296fb(regime);
                    bencher.iter(|| native_03ae745cab9296fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_03AE745CAB9296FB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_03ae745cab9296fb(regime);
                    bencher.iter(|| reference_03ae745cab9296fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6473E3E5157C4C3B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6473e3e5157c4c3b(regime);
                    bencher.iter(|| native_6473e3e5157c4c3b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6473E3E5157C4C3B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6473e3e5157c4c3b(regime);
                    bencher.iter(|| reference_6473e3e5157c4c3b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CBCB7FA05F03DA67.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cbcb7fa05f03da67(regime);
                    bencher.iter(|| native_cbcb7fa05f03da67(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CBCB7FA05F03DA67.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cbcb7fa05f03da67(regime);
                    bencher.iter(|| reference_cbcb7fa05f03da67(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2DA9CD634344A0D4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2da9cd634344a0d4(regime);
                    bencher.iter(|| native_2da9cd634344a0d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2DA9CD634344A0D4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2da9cd634344a0d4(regime);
                    bencher.iter(|| reference_2da9cd634344a0d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_931050B16D99428D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_931050b16d99428d(regime);
                    bencher.iter(|| native_931050b16d99428d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_931050B16D99428D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_931050b16d99428d(regime);
                    bencher.iter(|| reference_931050b16d99428d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_58A3008A9F2F72F3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_58a3008a9f2f72f3(regime);
                    bencher.iter(|| native_58a3008a9f2f72f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_58A3008A9F2F72F3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_58a3008a9f2f72f3(regime);
                    bencher.iter(|| reference_58a3008a9f2f72f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_49B56ECF11988C61.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_49b56ecf11988c61(regime);
                    bencher.iter(|| native_49b56ecf11988c61(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_49B56ECF11988C61.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_49b56ecf11988c61(regime);
                    bencher.iter(|| reference_49b56ecf11988c61(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_68D29E270037D7AE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_68d29e270037d7ae(regime);
                    bencher.iter(|| native_68d29e270037d7ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_68D29E270037D7AE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_68d29e270037d7ae(regime);
                    bencher.iter(|| reference_68d29e270037d7ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B7ACBECF9FA0EA1F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b7acbecf9fa0ea1f(regime);
                    bencher.iter(|| native_b7acbecf9fa0ea1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B7ACBECF9FA0EA1F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b7acbecf9fa0ea1f(regime);
                    bencher.iter(|| reference_b7acbecf9fa0ea1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7E516ED423E739E4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7e516ed423e739e4(regime);
                    bencher.iter(|| native_7e516ed423e739e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7E516ED423E739E4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7e516ed423e739e4(regime);
                    bencher.iter(|| reference_7e516ed423e739e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B7E1F1119FB4B4BB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b7e1f1119fb4b4bb(regime);
                    bencher.iter(|| native_b7e1f1119fb4b4bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B7E1F1119FB4B4BB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b7e1f1119fb4b4bb(regime);
                    bencher.iter(|| reference_b7e1f1119fb4b4bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3FC2D633B464122D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3fc2d633b464122d(regime);
                    bencher.iter(|| native_3fc2d633b464122d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3FC2D633B464122D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3fc2d633b464122d(regime);
                    bencher.iter(|| reference_3fc2d633b464122d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A5A97081FF521405.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a5a97081ff521405(regime);
                    bencher.iter(|| native_a5a97081ff521405(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A5A97081FF521405.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a5a97081ff521405(regime);
                    bencher.iter(|| reference_a5a97081ff521405(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F65364BD644D1484.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f65364bd644d1484(regime);
                    bencher.iter(|| native_f65364bd644d1484(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F65364BD644D1484.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f65364bd644d1484(regime);
                    bencher.iter(|| reference_f65364bd644d1484(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7DE02F633D26376C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7de02f633d26376c(regime);
                    bencher.iter(|| native_7de02f633d26376c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7DE02F633D26376C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7de02f633d26376c(regime);
                    bencher.iter(|| reference_7de02f633d26376c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_24788A9C72D4B17B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_24788a9c72d4b17b(regime);
                    bencher.iter(|| native_24788a9c72d4b17b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_24788A9C72D4B17B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_24788a9c72d4b17b(regime);
                    bencher.iter(|| reference_24788a9c72d4b17b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_64465B601FADD1F2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_64465b601fadd1f2(regime);
                    bencher.iter(|| native_64465b601fadd1f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_64465B601FADD1F2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_64465b601fadd1f2(regime);
                    bencher.iter(|| reference_64465b601fadd1f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A74AFE33E61F201C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a74afe33e61f201c(regime);
                    bencher.iter(|| native_a74afe33e61f201c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A74AFE33E61F201C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a74afe33e61f201c(regime);
                    bencher.iter(|| reference_a74afe33e61f201c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BBEA3C0E2C2351B7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bbea3c0e2c2351b7(regime);
                    bencher.iter(|| native_bbea3c0e2c2351b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BBEA3C0E2C2351B7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bbea3c0e2c2351b7(regime);
                    bencher.iter(|| reference_bbea3c0e2c2351b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CF546D000C2C69C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cf546d000c2c69c6(regime);
                    bencher.iter(|| native_cf546d000c2c69c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CF546D000C2C69C6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cf546d000c2c69c6(regime);
                    bencher.iter(|| reference_cf546d000c2c69c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7487B9212784B475.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7487b9212784b475(regime);
                    bencher.iter(|| native_7487b9212784b475(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7487B9212784B475.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7487b9212784b475(regime);
                    bencher.iter(|| reference_7487b9212784b475(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_40005F4FEA892216.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_40005f4fea892216(regime);
                    bencher.iter(|| native_40005f4fea892216(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_40005F4FEA892216.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_40005f4fea892216(regime);
                    bencher.iter(|| reference_40005f4fea892216(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7C31F4780DB1C5C5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7c31f4780db1c5c5(regime);
                    bencher.iter(|| native_7c31f4780db1c5c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7C31F4780DB1C5C5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7c31f4780db1c5c5(regime);
                    bencher.iter(|| reference_7c31f4780db1c5c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BB3C1EC2AD0F8F50.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bb3c1ec2ad0f8f50(regime);
                    bencher.iter(|| native_bb3c1ec2ad0f8f50(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BB3C1EC2AD0F8F50.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bb3c1ec2ad0f8f50(regime);
                    bencher.iter(|| reference_bb3c1ec2ad0f8f50(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A314F8165B2B919B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a314f8165b2b919b(regime);
                    bencher.iter(|| native_a314f8165b2b919b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A314F8165B2B919B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a314f8165b2b919b(regime);
                    bencher.iter(|| reference_a314f8165b2b919b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B601A680B6AE2812.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b601a680b6ae2812(regime);
                    bencher.iter(|| native_b601a680b6ae2812(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B601A680B6AE2812.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b601a680b6ae2812(regime);
                    bencher.iter(|| reference_b601a680b6ae2812(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_319CD33C2AE3D85C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_319cd33c2ae3d85c(regime);
                    bencher.iter(|| native_319cd33c2ae3d85c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_319CD33C2AE3D85C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_319cd33c2ae3d85c(regime);
                    bencher.iter(|| reference_319cd33c2ae3d85c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CC4FD7469AE73A77.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cc4fd7469ae73a77(regime);
                    bencher.iter(|| native_cc4fd7469ae73a77(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CC4FD7469AE73A77.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cc4fd7469ae73a77(regime);
                    bencher.iter(|| reference_cc4fd7469ae73a77(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_257BA9EE94CBFBEA , REFERENCE_257BA9EE94CBFBEA , NATIVE_C857224FDFA06DA7 , REFERENCE_C857224FDFA06DA7 , NATIVE_C114F8E2A5DA7487 , REFERENCE_C114F8E2A5DA7487 , NATIVE_3E00AC2C8A2FF615 , REFERENCE_3E00AC2C8A2FF615 , NATIVE_03AE745CAB9296FB , REFERENCE_03AE745CAB9296FB , NATIVE_6473E3E5157C4C3B , REFERENCE_6473E3E5157C4C3B , NATIVE_CBCB7FA05F03DA67 , REFERENCE_CBCB7FA05F03DA67 , NATIVE_2DA9CD634344A0D4 , REFERENCE_2DA9CD634344A0D4 , NATIVE_931050B16D99428D , REFERENCE_931050B16D99428D , NATIVE_58A3008A9F2F72F3 , REFERENCE_58A3008A9F2F72F3 , NATIVE_49B56ECF11988C61 , REFERENCE_49B56ECF11988C61 , NATIVE_68D29E270037D7AE , REFERENCE_68D29E270037D7AE , NATIVE_B7ACBECF9FA0EA1F , REFERENCE_B7ACBECF9FA0EA1F , NATIVE_7E516ED423E739E4 , REFERENCE_7E516ED423E739E4 , NATIVE_B7E1F1119FB4B4BB , REFERENCE_B7E1F1119FB4B4BB , NATIVE_3FC2D633B464122D , REFERENCE_3FC2D633B464122D , NATIVE_A5A97081FF521405 , REFERENCE_A5A97081FF521405 , NATIVE_F65364BD644D1484 , REFERENCE_F65364BD644D1484 , NATIVE_7DE02F633D26376C , REFERENCE_7DE02F633D26376C , NATIVE_24788A9C72D4B17B , REFERENCE_24788A9C72D4B17B , NATIVE_64465B601FADD1F2 , REFERENCE_64465B601FADD1F2 , NATIVE_A74AFE33E61F201C , REFERENCE_A74AFE33E61F201C , NATIVE_BBEA3C0E2C2351B7 , REFERENCE_BBEA3C0E2C2351B7 , NATIVE_CF546D000C2C69C6 , REFERENCE_CF546D000C2C69C6 , NATIVE_7487B9212784B475 , REFERENCE_7487B9212784B475 , NATIVE_40005F4FEA892216 , REFERENCE_40005F4FEA892216 , NATIVE_7C31F4780DB1C5C5 , REFERENCE_7C31F4780DB1C5C5 , NATIVE_BB3C1EC2AD0F8F50 , REFERENCE_BB3C1EC2AD0F8F50 , NATIVE_A314F8165B2B919B , REFERENCE_A314F8165B2B919B , NATIVE_B601A680B6AE2812 , REFERENCE_B601A680B6AE2812 , NATIVE_319CD33C2AE3D85C , REFERENCE_319CD33C2AE3D85C , NATIVE_CC4FD7469AE73A77 , REFERENCE_CC4FD7469AE73A77] , } , } ,);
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
