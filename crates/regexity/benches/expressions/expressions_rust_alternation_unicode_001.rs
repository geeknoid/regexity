//! Count workloads for related rust expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_rust_alternation_unicode_001";
regexity::regex!(Native0, "/\\*\\-{3}((?:.|\\n)*)\\-{3}\\*/", dialect = Rust);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Native1,
    "<a[^>]*\\shref=(?:\"([^\"]*)\"|'([^']*)'|([^\\s>]*))[^>]*>",
    dialect = Rust
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Native2,
    "<%\\-\\s*(?:var|fn)\\(\\s*\"([A-Za-z_$][A-Za-z0-9_$]*)\"\\s*\\)\\s*%>",
    dialect = Rust
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Native3, "\"(?:\\\\.|[^\\\\\"])*\"", dialect = Rust);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Native4,
    "data\\\\?\":\\{([^\\n]*?type\\\\?\":\\\\?\"(?:track|album)\\\\?\".*?)\\}(?:,\\\\?\"|\\\\?\\}\\\\]\\\\?})",
    dialect = Rust
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Native5, "(?s)</?(?:think|thinking)[^>]*>", dialect = Rust);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Native6,
    "(?i)(?:/Users|/home)/[A-Za-z0-9._-]+",
    dialect = Rust
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Native7,
    "(?i)(?:/Users|/home)/[A-Za-z0-9._-]+/\\.unsloth/studio",
    dialect = Rust
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Native8,
    "(?s)<(?:tool_call\\s+name=\"open_file\"\\s*|open_file\\s*)>\\s*<path>(.*?)</path>",
    dialect = Rust
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Native9,
    "<(?:parameter|param)\\s+name\\s*=\\s*\"([^\"]+)\"[^>]*>(.*?)</(?:parameter|param)>",
    dialect = Rust
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Native10,
    "<(?:MainMarkers|MarkerAsset)>([\\s\\S]*?)</(?:MainMarkers|MarkerAsset)>",
    dialect = Rust
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Native11,
    "<(?:MainPicture|MainImage)>([\\s\\S]*?)</(?:MainPicture|MainImage)>",
    dialect = Rust
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Native12,
    "```(?:python|scss|javascript)\\n([\\s\\S]*?)```",
    dialect = Rust
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Native13,
    "\\.(?:recv|recv_from|read|read_exact|read_to_end|read_to_string|read_line)\\(\\s*&mut\\s+([a-z_][a-z0-9_]*)",
    dialect = Rust
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Native14,
    "(?i)(?:api[_-]?key|x-api-key)\\s*[:=]\\s*[\"']?[a-z0-9_\\-]{8,}[\"']?",
    dialect = Rust
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Native15,
    "(?i)(?:episodio|ep|cap|capitulo)\\s*(\\d+)",
    dialect = Rust
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Native16,
    "(?i)(?:reset(?:s)?|retry|available)\\s+(?:at|after|in)\\s+(\\d{4}-\\d{2}-\\d{2}[T ]\\d{2}:\\d{2}:\\d{2})",
    dialect = Rust
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Native17,
    "(?:@[A-Za-z][\\w:.$-]*|v-on:[A-Za-z][\\w:.$-]*)\\s*=\\s*[\"']([^\"']+)[\"']",
    dialect = Rust
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Native18,
    "(?:src|href)\\s*=\\s*[\"']([^\"']+)[\"']",
    dialect = Rust
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Native19,
    "(?:Out of memory|Memory cgroup out of memory): Killed process (\\d+) \\(buck2(?:-daemon)?\\)",
    dialect = Rust
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Native20, "(?:/home|/Users)/[^\\s\\\"']+", dialect = Rust);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Native21,
    "(?i)(?:🚫|⚠\u{fe0f}?|❗|ℹ\u{fe0f}?)\\s*(?:no\\s+streams?\\s+(?:found|available)|streams?\\s+filtered|streams?\\s+blocked|filtered)",
    dialect = Rust
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Native22,
    "((?<name>.*?)\\s?<(?<email>.*)>)|(?<name_without_email>.*)",
    dialect = Rust
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Native23,
    "(/target/(.+?)/build/)|(\\\\target\\\\(.+?)\\\\build\\\\)",
    dialect = Rust
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Native24,
    "(notmatched)|(\\d{4})-(\\d{2})-(\\d{2})",
    dialect = Rust
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Native25, "(?s)(`[^`]*`|```.*?```)|(<|>)", dialect = Rust);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Native26,
    "(?i)does not exist|could not find key|Domain .* not found",
    dialect = Rust
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Native27,
    "['\"]use memo['\"]|\\Wuse[A-Z]|<\\/|\\/>",
    dialect = Rust
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Native28, "\\s*\\* ?|\\.", dialect = Rust);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Native29,
    "(?:from '(\\.[^']*)'|import '(\\.[^']*)'|require\\('(\\.[^']*)'\\))",
    dialect = Rust
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Native30, "\"([^\"]+)\"|'([^']+)'", dialect = Rust);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Native31,
    "(?m)\"[^\"\\n]+\"|'[^'\\n]+'|`[^`\\n]+`",
    dialect = Rust
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 3606usize,
        id: "ebf96f5f9392f106",
        pattern: "/\\*\\-{3}((?:.|\\n)*)\\-{3}\\*/",
        engine: "Rust regex",
        url: "https://github.com/biomejs/biome/blob/e2fc03669886732ac9c768aa00f3ffae46241848/xtask/coverage/src/js/test262.rs#L195",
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
        index: 4353usize,
        id: "c08e6e58458ae93e",
        pattern: "<a[^>]*\\shref=(?:\"([^\"]*)\"|'([^']*)'|([^\\s>]*))[^>]*>",
        engine: "Rust regex",
        url: "https://github.com/medialab/xan/blob/60a89e5e2644400dec0f227f0d75ef3962ef92ed/src/cmd/scrape.rs#L229",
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
        index: 4233usize,
        id: "dd587c2e0611e4b1",
        pattern: "<%\\-\\s*(?:var|fn)\\(\\s*\"([A-Za-z_$][A-Za-z0-9_$]*)\"\\s*\\)\\s*%>",
        engine: "Rust regex",
        url: "https://github.com/web-infra-dev/rspack/blob/19f07b50cccabb05ec3eae47c79fb4d0a6889d11/crates/rspack_plugin_runtime/src/helpers.rs#L416",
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
        index: 14245usize,
        id: "3f04873dbe9a66d7",
        pattern: "\"(?:\\\\.|[^\\\\\"])*\"",
        engine: "Rust regex",
        url: "https://github.com/kanaka/mal/blob/2bbfaa54cca4908efc90b4173b1406e260788e8a/impls/rust/reader.rs#L37",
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
        index: 14636usize,
        id: "cd8573c279f0e898",
        pattern: "data\\\\?\":\\{([^\\n]*?type\\\\?\":\\\\?\"(?:track|album)\\\\?\".*?)\\}(?:,\\\\?\"|\\\\?\\}\\\\]\\\\?})",
        engine: "Rust regex",
        url: "https://github.com/twofolp/tucus-playes/blob/4229fa7b53a7f648418adc5487c7344326345de6/src-tauri/src/lib.rs#L3264",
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
        index: 14221usize,
        id: "6a56ca188991df8e",
        pattern: "(?s)</?(?:think|thinking)[^>]*>",
        engine: "Rust regex",
        url: "https://github.com/Hmbown/CodeWhale/blob/53cfc37011c2e131c3e1dbd0f0845631b3634f37/crates/core/src/tool_parser.rs#L127",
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
        index: 14103usize,
        id: "e5499ee05511542f",
        pattern: "(?i)(?:/Users|/home)/[A-Za-z0-9._-]+",
        engine: "Rust regex",
        url: "https://github.com/unslothai/unsloth/blob/e1653bcd1da874466da48ee5360ff60fc10d7973/studio/src-tauri/src/diagnostics/redaction.rs#L176",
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
        index: 14102usize,
        id: "d957e24e1f9be86a",
        pattern: "(?i)(?:/Users|/home)/[A-Za-z0-9._-]+/\\.unsloth/studio",
        engine: "Rust regex",
        url: "https://github.com/unslothai/unsloth/blob/e1653bcd1da874466da48ee5360ff60fc10d7973/studio/src-tauri/src/diagnostics/redaction.rs#L171",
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
        index: 14649usize,
        id: "64f7c0cd03d9e25d",
        pattern: "(?s)<(?:tool_call\\s+name=\"open_file\"\\s*|open_file\\s*)>\\s*<path>(.*?)</path>",
        engine: "Rust regex",
        url: "https://github.com/TuringWorks/vibecody/blob/8c69d8ef659396e7d867090e9a8a9d50ac0127b6/vibecli/vibecli-cli/src/voice_tools.rs#L274",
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
        index: 14222usize,
        id: "15bc2948377e0a20",
        pattern: "<(?:parameter|param)\\s+name\\s*=\\s*\"([^\"]+)\"[^>]*>(.*?)</(?:parameter|param)>",
        engine: "Rust regex",
        url: "https://github.com/Hmbown/CodeWhale/blob/53cfc37011c2e131c3e1dbd0f0845631b3634f37/crates/core/src/tool_parser.rs#L260",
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
        index: 14663usize,
        id: "72df390b28e08754",
        pattern: "<(?:MainMarkers|MarkerAsset)>([\\s\\S]*?)</(?:MainMarkers|MarkerAsset)>",
        engine: "Rust regex",
        url: "https://github.com/PostPerfection/dcpdoctor/blob/175b71cc99861b9da45b38454734f4316d66a93e/rust/crates/dcpdoctor-core/src/validators.rs#L1181",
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
        index: 14660usize,
        id: "ccd639125cafcaac",
        pattern: "<(?:MainPicture|MainImage)>([\\s\\S]*?)</(?:MainPicture|MainImage)>",
        engine: "Rust regex",
        url: "https://github.com/PostPerfection/dcpdoctor/blob/175b71cc99861b9da45b38454734f4316d66a93e/rust/crates/dcpdoctor-core/src/validators.rs#L388",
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
        index: 13038usize,
        id: "0ea9e2e7c09c583c",
        pattern: "```(?:python|scss|javascript)\\n([\\s\\S]*?)```",
        engine: "Rust regex",
        url: "https://github.com/medialab/xan/blob/60a89e5e2644400dec0f227f0d75ef3962ef92ed/src/cmd/help.rs#L606",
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
        index: 14622usize,
        id: "13fee5a8be7aa65b",
        pattern: "\\.(?:recv|recv_from|read|read_exact|read_to_end|read_to_string|read_line)\\(\\s*&mut\\s+([a-z_][a-z0-9_]*)",
        engine: "Rust regex",
        url: "https://github.com/IBMark/verum/blob/c5e5a83dfdf85ed8d8dc21cd42c285a09201833c/crates/verum-lumen/src/taint.rs#L608",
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
        index: 14473usize,
        id: "1f4ee93cf8ebf9a8",
        pattern: "(?i)(?:api[_-]?key|x-api-key)\\s*[:=]\\s*[\"']?[a-z0-9_\\-]{8,}[\"']?",
        engine: "Rust regex",
        url: "https://github.com/microsoft/agent-governance-toolkit/blob/46463ef8689433817fcc0c582a7881f515d4df15/agent-governance-rust/agentmesh-mcp/src/mcp/redactor.rs#L89",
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
        index: 14871usize,
        id: "e0b8f769bd7eaf51",
        pattern: "(?i)(?:episodio|ep|cap|capitulo)\\s*(\\d+)",
        engine: "Rust regex",
        url: "https://github.com/SteveenR-A/AniCS/blob/cbd2f4b392bc4b9a2ccd7b7058caf829b5d3e0e5/src-tauri/src/scrapers/mundodonghua.rs#L167",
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
        index: 14862usize,
        id: "5f403a8468075221",
        pattern: "(?i)(?:reset(?:s)?|retry|available)\\s+(?:at|after|in)\\s+(\\d{4}-\\d{2}-\\d{2}[T ]\\d{2}:\\d{2}:\\d{2})",
        engine: "Rust regex",
        url: "https://github.com/jayson-lennon/jinn/blob/bac5c8d0007e700e6f91bb05aa0dcd72492621e5/crates/jinn-provider/src/service.rs#L158",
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
        index: 14350usize,
        id: "7357ddb22a7d7ebd",
        pattern: "(?:@[A-Za-z][\\w:.$-]*|v-on:[A-Za-z][\\w:.$-]*)\\s*=\\s*[\"']([^\"']+)[\"']",
        engine: "Rust regex",
        url: "https://github.com/pinoox/neuromesh/blob/0748fe05c36ffcd75d1c1490f68ee815f5f6d915/crates/neuromesh-parser/src/vue.rs#L143",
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
        index: 14561usize,
        id: "340bac3cfaa98154",
        pattern: "(?:src|href)\\s*=\\s*[\"']([^\"']+)[\"']",
        engine: "Rust regex",
        url: "https://github.com/alexncode/CYOA-Manager/blob/627ec29e5ebed41723adcc87cc986ed61a4205c9/src-tauri/src/commands.rs#L1283",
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
        index: 917usize,
        id: "634be883587bc018",
        pattern: "(?:Out of memory|Memory cgroup out of memory): Killed process (\\d+) \\(buck2(?:-daemon)?\\)",
        engine: "Rust regex",
        url: "https://github.com/facebook/buck2/blob/6200659522f23add84a9cd842e6689ba7556caca/app/buck2_client_ctx/src/subscribers/oom.rs#L25",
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
        index: 14439usize,
        id: "96b2dcbb0d0a8222",
        pattern: "(?:/home|/Users)/[^\\s\\\"']+",
        engine: "Rust regex",
        url: "https://github.com/heidi-dang/heidi-cli/blob/bb7c82799a7fb2d2ebc97be51dd06bb223745505/crates/fdx/src/intelligence/calibration/evaluate.rs#L31",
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
        index: 14495usize,
        id: "46bf03b7e1c7f920",
        pattern: "(?i)(?:🚫|⚠\u{fe0f}?|❗|ℹ\u{fe0f}?)\\s*(?:no\\s+streams?\\s+(?:found|available)|streams?\\s+filtered|streams?\\s+blocked|filtered)",
        engine: "Rust regex",
        url: "https://github.com/harborstremio/harbor/blob/0117755855d3f43960bad3f9f62b69ef851d5991/harbor-core/src/trust.rs#L74",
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
        index: 577usize,
        id: "3677591835530b47",
        pattern: "((?<name>.*?)\\s?<(?<email>.*)>)|(?<name_without_email>.*)",
        engine: "Rust regex",
        url: "https://github.com/facebook/sapling/blob/ec5a6d75a0f6cccccdeeb78195281fcc4b532f93/eden/mononoke/git/git_types/src/derive_commit.rs#L55",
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
        index: 14274usize,
        id: "45589771e68de16d",
        pattern: "(/target/(.+?)/build/)|(\\\\target\\\\(.+?)\\\\build\\\\)",
        engine: "Rust regex",
        url: "https://github.com/EasyTier/EasyTier/blob/164e2db6aecd13117d840821d5b889b51cb7c463/easytier/build/main.rs#L34",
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
        index: 14006usize,
        id: "841af01c8e6bea7e",
        pattern: "(notmatched)|(\\d{4})-(\\d{2})-(\\d{2})",
        engine: "Rust regex",
        url: "https://github.com/vercel/next.js/blob/7421a868ad7eb878efcaa27cbc280b39e72ed757/turbopack/crates/turbo-esregex/src/lib.rs#L408",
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
        index: 1713usize,
        id: "1db72b96bd34b33b",
        pattern: "(?s)(`[^`]*`|```.*?```)|(<|>)",
        engine: "Rust regex",
        url: "https://github.com/facebook/buck2/blob/6200659522f23add84a9cd842e6689ba7556caca/app/buck2_cmd_docs_client/src/help_doc.rs#L421",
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
        index: 1591usize,
        id: "6c9cee9961c5d69e",
        pattern: "(?i)does not exist|could not find key|Domain .* not found",
        engine: "Rust regex",
        url: "https://github.com/jdx/mise/blob/1b78447a2850cd245dcf1636ebd699fc09cdc989/src/system/defaults.rs#L221",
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
        index: 14179usize,
        id: "e0373685f5308578",
        pattern: "['\"]use memo['\"]|\\Wuse[A-Z]|<\\/|\\/>",
        engine: "Rust regex",
        url: "https://github.com/vercel/next.js/blob/7421a868ad7eb878efcaa27cbc280b39e72ed757/crates/next-core/src/next_shared/webpack_rules/babel.rs#L224",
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
        index: 8260usize,
        id: "b2aa4fee4321340d",
        pattern: "\\s*\\* ?|\\.",
        engine: "Rust regex",
        url: "https://github.com/denoland/deno_doc/blob/3f60f02414ba3e4087fd4d36e110c6fa1ee5bf41/src/html/util.rs#L29",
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
        index: 13997usize,
        id: "f3071bfd8c8e2e54",
        pattern: "(?:from '(\\.[^']*)'|import '(\\.[^']*)'|require\\('(\\.[^']*)'\\))",
        engine: "Rust regex",
        url: "https://github.com/vercel/next.js/blob/7421a868ad7eb878efcaa27cbc280b39e72ed757/crates/next-taskless/src/lib.rs#L97",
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
        index: 14390usize,
        id: "ca8f1c1f8d79fd30",
        pattern: "\"([^\"]+)\"|'([^']+)'",
        engine: "Rust regex",
        url: "https://github.com/rvben/upd/blob/e9e228046f4cd15a9ebeb8f92930a1c8af160a68/src/updater/pyproject.rs#L984",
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
        index: 1640usize,
        id: "c31ae912c230b328",
        pattern: "(?m)\"[^\"\\n]+\"|'[^'\\n]+'|`[^`\\n]+`",
        engine: "Rust regex",
        url: "https://github.com/medialab/xan/blob/60a89e5e2644400dec0f227f0d75ef3962ef92ed/src/cmd/help.rs#L662",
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
    fn setup_native_ebf96f5f9392f106(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EBF96F5F9392F106,
        GROUP_NAME,
        "count_rust_3_n_3_ebf96f5f9392f106"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ebf96f5f9392f106)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ebf96f5f9392f106)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ebf96f5f9392f106)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ebf96f5f9392f106)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ebf96f5f9392f106)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ebf96f5f9392f106)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ebf96f5f9392f106)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ebf96f5f9392f106)]
    #[bench::space_run(args = (8usize), setup = setup_native_ebf96f5f9392f106)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ebf96f5f9392f106)]
    #[bench::alternating(args = (10usize), setup = setup_native_ebf96f5f9392f106)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ebf96f5f9392f106)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ebf96f5f9392f106)]
    fn native_ebf96f5f9392f106(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ebf96f5f9392f106"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ebf96f5f9392f106(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EBF96F5F9392F106,
        GROUP_NAME,
        "count_rust_3_n_3_ebf96f5f9392f106"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ebf96f5f9392f106)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ebf96f5f9392f106)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ebf96f5f9392f106)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ebf96f5f9392f106)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ebf96f5f9392f106)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ebf96f5f9392f106)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ebf96f5f9392f106)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ebf96f5f9392f106)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ebf96f5f9392f106)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ebf96f5f9392f106)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ebf96f5f9392f106)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ebf96f5f9392f106)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ebf96f5f9392f106)]
    fn reference_ebf96f5f9392f106(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ebf96f5f9392f106"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c08e6e58458ae93e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C08E6E58458AE93E,
        GROUP_NAME,
        "count_rust_a_shref_s_c08e6e58458ae93e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c08e6e58458ae93e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c08e6e58458ae93e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c08e6e58458ae93e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c08e6e58458ae93e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c08e6e58458ae93e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c08e6e58458ae93e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c08e6e58458ae93e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c08e6e58458ae93e)]
    #[bench::space_run(args = (8usize), setup = setup_native_c08e6e58458ae93e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c08e6e58458ae93e)]
    #[bench::alternating(args = (10usize), setup = setup_native_c08e6e58458ae93e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c08e6e58458ae93e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c08e6e58458ae93e)]
    fn native_c08e6e58458ae93e(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c08e6e58458ae93e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c08e6e58458ae93e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C08E6E58458AE93E,
        GROUP_NAME,
        "count_rust_a_shref_s_c08e6e58458ae93e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c08e6e58458ae93e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c08e6e58458ae93e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c08e6e58458ae93e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c08e6e58458ae93e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c08e6e58458ae93e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c08e6e58458ae93e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c08e6e58458ae93e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c08e6e58458ae93e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c08e6e58458ae93e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c08e6e58458ae93e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c08e6e58458ae93e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c08e6e58458ae93e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c08e6e58458ae93e)]
    fn reference_c08e6e58458ae93e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c08e6e58458ae93e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dd587c2e0611e4b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DD587C2E0611E4B1,
        GROUP_NAME,
        "count_rust_s_var_fn_s_dd587c2e0611e4b1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dd587c2e0611e4b1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dd587c2e0611e4b1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dd587c2e0611e4b1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dd587c2e0611e4b1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dd587c2e0611e4b1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dd587c2e0611e4b1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dd587c2e0611e4b1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dd587c2e0611e4b1)]
    #[bench::space_run(args = (8usize), setup = setup_native_dd587c2e0611e4b1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dd587c2e0611e4b1)]
    #[bench::alternating(args = (10usize), setup = setup_native_dd587c2e0611e4b1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dd587c2e0611e4b1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dd587c2e0611e4b1)]
    fn native_dd587c2e0611e4b1(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dd587c2e0611e4b1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dd587c2e0611e4b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DD587C2E0611E4B1,
        GROUP_NAME,
        "count_rust_s_var_fn_s_dd587c2e0611e4b1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dd587c2e0611e4b1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dd587c2e0611e4b1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dd587c2e0611e4b1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dd587c2e0611e4b1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dd587c2e0611e4b1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dd587c2e0611e4b1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dd587c2e0611e4b1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dd587c2e0611e4b1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dd587c2e0611e4b1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dd587c2e0611e4b1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dd587c2e0611e4b1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dd587c2e0611e4b1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dd587c2e0611e4b1)]
    fn reference_dd587c2e0611e4b1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dd587c2e0611e4b1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3f04873dbe9a66d7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3F04873DBE9A66D7,
        GROUP_NAME,
        "count_rust_pattern_3f04873dbe9a66d7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3f04873dbe9a66d7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3f04873dbe9a66d7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3f04873dbe9a66d7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3f04873dbe9a66d7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3f04873dbe9a66d7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3f04873dbe9a66d7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3f04873dbe9a66d7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3f04873dbe9a66d7)]
    #[bench::space_run(args = (8usize), setup = setup_native_3f04873dbe9a66d7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3f04873dbe9a66d7)]
    #[bench::alternating(args = (10usize), setup = setup_native_3f04873dbe9a66d7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3f04873dbe9a66d7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3f04873dbe9a66d7)]
    fn native_3f04873dbe9a66d7(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3f04873dbe9a66d7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3f04873dbe9a66d7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3F04873DBE9A66D7,
        GROUP_NAME,
        "count_rust_pattern_3f04873dbe9a66d7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3f04873dbe9a66d7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3f04873dbe9a66d7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3f04873dbe9a66d7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3f04873dbe9a66d7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3f04873dbe9a66d7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3f04873dbe9a66d7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3f04873dbe9a66d7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3f04873dbe9a66d7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3f04873dbe9a66d7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3f04873dbe9a66d7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3f04873dbe9a66d7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3f04873dbe9a66d7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3f04873dbe9a66d7)]
    fn reference_3f04873dbe9a66d7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3f04873dbe9a66d7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cd8573c279f0e898(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CD8573C279F0E898,
        GROUP_NAME,
        "count_rust_data_n_type_track_cd8573c279f0e898"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cd8573c279f0e898)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cd8573c279f0e898)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cd8573c279f0e898)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cd8573c279f0e898)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cd8573c279f0e898)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cd8573c279f0e898)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cd8573c279f0e898)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cd8573c279f0e898)]
    #[bench::space_run(args = (8usize), setup = setup_native_cd8573c279f0e898)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cd8573c279f0e898)]
    #[bench::alternating(args = (10usize), setup = setup_native_cd8573c279f0e898)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cd8573c279f0e898)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cd8573c279f0e898)]
    fn native_cd8573c279f0e898(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cd8573c279f0e898"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cd8573c279f0e898(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CD8573C279F0E898,
        GROUP_NAME,
        "count_rust_data_n_type_track_cd8573c279f0e898"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cd8573c279f0e898)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cd8573c279f0e898)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cd8573c279f0e898)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cd8573c279f0e898)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cd8573c279f0e898)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cd8573c279f0e898)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cd8573c279f0e898)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cd8573c279f0e898)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cd8573c279f0e898)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cd8573c279f0e898)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cd8573c279f0e898)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cd8573c279f0e898)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cd8573c279f0e898)]
    fn reference_cd8573c279f0e898(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cd8573c279f0e898"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6a56ca188991df8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6A56CA188991DF8E,
        GROUP_NAME,
        "count_rust_s_think_thinking_6a56ca188991df8e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6a56ca188991df8e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6a56ca188991df8e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6a56ca188991df8e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6a56ca188991df8e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6a56ca188991df8e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6a56ca188991df8e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6a56ca188991df8e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6a56ca188991df8e)]
    #[bench::space_run(args = (8usize), setup = setup_native_6a56ca188991df8e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6a56ca188991df8e)]
    #[bench::alternating(args = (10usize), setup = setup_native_6a56ca188991df8e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6a56ca188991df8e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6a56ca188991df8e)]
    fn native_6a56ca188991df8e(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6a56ca188991df8e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6a56ca188991df8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6A56CA188991DF8E,
        GROUP_NAME,
        "count_rust_s_think_thinking_6a56ca188991df8e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6a56ca188991df8e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6a56ca188991df8e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6a56ca188991df8e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6a56ca188991df8e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6a56ca188991df8e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6a56ca188991df8e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6a56ca188991df8e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6a56ca188991df8e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6a56ca188991df8e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6a56ca188991df8e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6a56ca188991df8e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6a56ca188991df8e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6a56ca188991df8e)]
    fn reference_6a56ca188991df8e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6a56ca188991df8e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e5499ee05511542f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E5499EE05511542F,
        GROUP_NAME,
        "count_rust_i_users_home_a_e5499ee05511542f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e5499ee05511542f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e5499ee05511542f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e5499ee05511542f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e5499ee05511542f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e5499ee05511542f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e5499ee05511542f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e5499ee05511542f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e5499ee05511542f)]
    #[bench::space_run(args = (8usize), setup = setup_native_e5499ee05511542f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e5499ee05511542f)]
    #[bench::alternating(args = (10usize), setup = setup_native_e5499ee05511542f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e5499ee05511542f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e5499ee05511542f)]
    fn native_e5499ee05511542f(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e5499ee05511542f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e5499ee05511542f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E5499EE05511542F,
        GROUP_NAME,
        "count_rust_i_users_home_a_e5499ee05511542f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e5499ee05511542f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e5499ee05511542f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e5499ee05511542f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e5499ee05511542f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e5499ee05511542f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e5499ee05511542f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e5499ee05511542f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e5499ee05511542f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e5499ee05511542f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e5499ee05511542f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e5499ee05511542f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e5499ee05511542f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e5499ee05511542f)]
    fn reference_e5499ee05511542f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e5499ee05511542f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d957e24e1f9be86a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D957E24E1F9BE86A,
        GROUP_NAME,
        "count_rust_i_users_home_a_d957e24e1f9be86a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d957e24e1f9be86a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d957e24e1f9be86a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d957e24e1f9be86a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d957e24e1f9be86a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d957e24e1f9be86a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d957e24e1f9be86a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d957e24e1f9be86a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d957e24e1f9be86a)]
    #[bench::space_run(args = (8usize), setup = setup_native_d957e24e1f9be86a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d957e24e1f9be86a)]
    #[bench::alternating(args = (10usize), setup = setup_native_d957e24e1f9be86a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d957e24e1f9be86a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d957e24e1f9be86a)]
    fn native_d957e24e1f9be86a(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d957e24e1f9be86a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d957e24e1f9be86a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D957E24E1F9BE86A,
        GROUP_NAME,
        "count_rust_i_users_home_a_d957e24e1f9be86a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d957e24e1f9be86a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d957e24e1f9be86a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d957e24e1f9be86a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d957e24e1f9be86a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d957e24e1f9be86a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d957e24e1f9be86a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d957e24e1f9be86a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d957e24e1f9be86a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d957e24e1f9be86a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d957e24e1f9be86a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d957e24e1f9be86a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d957e24e1f9be86a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d957e24e1f9be86a)]
    fn reference_d957e24e1f9be86a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d957e24e1f9be86a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_64f7c0cd03d9e25d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_64F7C0CD03D9E25D,
        GROUP_NAME,
        "count_rust_s_tool_call_s_64f7c0cd03d9e25d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_64f7c0cd03d9e25d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_64f7c0cd03d9e25d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_64f7c0cd03d9e25d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_64f7c0cd03d9e25d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_64f7c0cd03d9e25d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_64f7c0cd03d9e25d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_64f7c0cd03d9e25d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_64f7c0cd03d9e25d)]
    #[bench::space_run(args = (8usize), setup = setup_native_64f7c0cd03d9e25d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_64f7c0cd03d9e25d)]
    #[bench::alternating(args = (10usize), setup = setup_native_64f7c0cd03d9e25d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_64f7c0cd03d9e25d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_64f7c0cd03d9e25d)]
    fn native_64f7c0cd03d9e25d(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_64f7c0cd03d9e25d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_64f7c0cd03d9e25d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_64F7C0CD03D9E25D,
        GROUP_NAME,
        "count_rust_s_tool_call_s_64f7c0cd03d9e25d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_64f7c0cd03d9e25d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_64f7c0cd03d9e25d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_64f7c0cd03d9e25d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_64f7c0cd03d9e25d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_64f7c0cd03d9e25d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_64f7c0cd03d9e25d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_64f7c0cd03d9e25d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_64f7c0cd03d9e25d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_64f7c0cd03d9e25d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_64f7c0cd03d9e25d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_64f7c0cd03d9e25d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_64f7c0cd03d9e25d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_64f7c0cd03d9e25d)]
    fn reference_64f7c0cd03d9e25d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_64f7c0cd03d9e25d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_15bc2948377e0a20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_15BC2948377E0A20,
        GROUP_NAME,
        "count_rust_parameter_param_s_name_15bc2948377e0a20"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_15bc2948377e0a20)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_15bc2948377e0a20)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_15bc2948377e0a20)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_15bc2948377e0a20)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_15bc2948377e0a20)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_15bc2948377e0a20)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_15bc2948377e0a20)]
    #[bench::zero_run(args = (7usize), setup = setup_native_15bc2948377e0a20)]
    #[bench::space_run(args = (8usize), setup = setup_native_15bc2948377e0a20)]
    #[bench::newline_run(args = (9usize), setup = setup_native_15bc2948377e0a20)]
    #[bench::alternating(args = (10usize), setup = setup_native_15bc2948377e0a20)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_15bc2948377e0a20)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_15bc2948377e0a20)]
    fn native_15bc2948377e0a20(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_15bc2948377e0a20"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_15bc2948377e0a20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_15BC2948377E0A20,
        GROUP_NAME,
        "count_rust_parameter_param_s_name_15bc2948377e0a20"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_15bc2948377e0a20)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_15bc2948377e0a20)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_15bc2948377e0a20)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_15bc2948377e0a20)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_15bc2948377e0a20)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_15bc2948377e0a20)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_15bc2948377e0a20)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_15bc2948377e0a20)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_15bc2948377e0a20)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_15bc2948377e0a20)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_15bc2948377e0a20)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_15bc2948377e0a20)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_15bc2948377e0a20)]
    fn reference_15bc2948377e0a20(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_15bc2948377e0a20"
        );
        std::hint::black_box(result)
    }
    fn setup_native_72df390b28e08754(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_72DF390B28E08754,
        GROUP_NAME,
        "count_rust_mainmarkers_markerasset_s_s_72df390b28e08754"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_72df390b28e08754)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_72df390b28e08754)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_72df390b28e08754)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_72df390b28e08754)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_72df390b28e08754)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_72df390b28e08754)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_72df390b28e08754)]
    #[bench::zero_run(args = (7usize), setup = setup_native_72df390b28e08754)]
    #[bench::space_run(args = (8usize), setup = setup_native_72df390b28e08754)]
    #[bench::newline_run(args = (9usize), setup = setup_native_72df390b28e08754)]
    #[bench::alternating(args = (10usize), setup = setup_native_72df390b28e08754)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_72df390b28e08754)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_72df390b28e08754)]
    fn native_72df390b28e08754(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_72df390b28e08754"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_72df390b28e08754(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_72DF390B28E08754,
        GROUP_NAME,
        "count_rust_mainmarkers_markerasset_s_s_72df390b28e08754"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_72df390b28e08754)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_72df390b28e08754)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_72df390b28e08754)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_72df390b28e08754)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_72df390b28e08754)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_72df390b28e08754)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_72df390b28e08754)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_72df390b28e08754)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_72df390b28e08754)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_72df390b28e08754)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_72df390b28e08754)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_72df390b28e08754)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_72df390b28e08754)]
    fn reference_72df390b28e08754(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_72df390b28e08754"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ccd639125cafcaac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CCD639125CAFCAAC,
        GROUP_NAME,
        "count_rust_mainpicture_mainimage_s_s_ccd639125cafcaac"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ccd639125cafcaac)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ccd639125cafcaac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ccd639125cafcaac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ccd639125cafcaac)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ccd639125cafcaac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ccd639125cafcaac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ccd639125cafcaac)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ccd639125cafcaac)]
    #[bench::space_run(args = (8usize), setup = setup_native_ccd639125cafcaac)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ccd639125cafcaac)]
    #[bench::alternating(args = (10usize), setup = setup_native_ccd639125cafcaac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ccd639125cafcaac)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ccd639125cafcaac)]
    fn native_ccd639125cafcaac(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ccd639125cafcaac"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ccd639125cafcaac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CCD639125CAFCAAC,
        GROUP_NAME,
        "count_rust_mainpicture_mainimage_s_s_ccd639125cafcaac"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ccd639125cafcaac)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ccd639125cafcaac)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ccd639125cafcaac)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ccd639125cafcaac)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ccd639125cafcaac)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ccd639125cafcaac)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ccd639125cafcaac)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ccd639125cafcaac)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ccd639125cafcaac)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ccd639125cafcaac)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ccd639125cafcaac)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ccd639125cafcaac)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ccd639125cafcaac)]
    fn reference_ccd639125cafcaac(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ccd639125cafcaac"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0ea9e2e7c09c583c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0EA9E2E7C09C583C,
        GROUP_NAME,
        "count_rust_python_scss_javascript_n_0ea9e2e7c09c583c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0ea9e2e7c09c583c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0ea9e2e7c09c583c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0ea9e2e7c09c583c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0ea9e2e7c09c583c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0ea9e2e7c09c583c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0ea9e2e7c09c583c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0ea9e2e7c09c583c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0ea9e2e7c09c583c)]
    #[bench::space_run(args = (8usize), setup = setup_native_0ea9e2e7c09c583c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0ea9e2e7c09c583c)]
    #[bench::alternating(args = (10usize), setup = setup_native_0ea9e2e7c09c583c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0ea9e2e7c09c583c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0ea9e2e7c09c583c)]
    fn native_0ea9e2e7c09c583c(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0ea9e2e7c09c583c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0ea9e2e7c09c583c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0EA9E2E7C09C583C,
        GROUP_NAME,
        "count_rust_python_scss_javascript_n_0ea9e2e7c09c583c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0ea9e2e7c09c583c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0ea9e2e7c09c583c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0ea9e2e7c09c583c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0ea9e2e7c09c583c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0ea9e2e7c09c583c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0ea9e2e7c09c583c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0ea9e2e7c09c583c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0ea9e2e7c09c583c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0ea9e2e7c09c583c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0ea9e2e7c09c583c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0ea9e2e7c09c583c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0ea9e2e7c09c583c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0ea9e2e7c09c583c)]
    fn reference_0ea9e2e7c09c583c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0ea9e2e7c09c583c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_13fee5a8be7aa65b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_13FEE5A8BE7AA65B,
        GROUP_NAME,
        "count_rust_recv_recv_from_read_13fee5a8be7aa65b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_13fee5a8be7aa65b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_13fee5a8be7aa65b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_13fee5a8be7aa65b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_13fee5a8be7aa65b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_13fee5a8be7aa65b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_13fee5a8be7aa65b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_13fee5a8be7aa65b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_13fee5a8be7aa65b)]
    #[bench::space_run(args = (8usize), setup = setup_native_13fee5a8be7aa65b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_13fee5a8be7aa65b)]
    #[bench::alternating(args = (10usize), setup = setup_native_13fee5a8be7aa65b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_13fee5a8be7aa65b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_13fee5a8be7aa65b)]
    fn native_13fee5a8be7aa65b(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_13fee5a8be7aa65b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_13fee5a8be7aa65b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_13FEE5A8BE7AA65B,
        GROUP_NAME,
        "count_rust_recv_recv_from_read_13fee5a8be7aa65b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_13fee5a8be7aa65b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_13fee5a8be7aa65b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_13fee5a8be7aa65b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_13fee5a8be7aa65b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_13fee5a8be7aa65b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_13fee5a8be7aa65b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_13fee5a8be7aa65b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_13fee5a8be7aa65b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_13fee5a8be7aa65b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_13fee5a8be7aa65b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_13fee5a8be7aa65b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_13fee5a8be7aa65b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_13fee5a8be7aa65b)]
    fn reference_13fee5a8be7aa65b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_13fee5a8be7aa65b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1f4ee93cf8ebf9a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1F4EE93CF8EBF9A8,
        GROUP_NAME,
        "count_rust_i_api_key_x_1f4ee93cf8ebf9a8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1f4ee93cf8ebf9a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1f4ee93cf8ebf9a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1f4ee93cf8ebf9a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1f4ee93cf8ebf9a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1f4ee93cf8ebf9a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1f4ee93cf8ebf9a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1f4ee93cf8ebf9a8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1f4ee93cf8ebf9a8)]
    #[bench::space_run(args = (8usize), setup = setup_native_1f4ee93cf8ebf9a8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1f4ee93cf8ebf9a8)]
    #[bench::alternating(args = (10usize), setup = setup_native_1f4ee93cf8ebf9a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1f4ee93cf8ebf9a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1f4ee93cf8ebf9a8)]
    fn native_1f4ee93cf8ebf9a8(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1f4ee93cf8ebf9a8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1f4ee93cf8ebf9a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1F4EE93CF8EBF9A8,
        GROUP_NAME,
        "count_rust_i_api_key_x_1f4ee93cf8ebf9a8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1f4ee93cf8ebf9a8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1f4ee93cf8ebf9a8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1f4ee93cf8ebf9a8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1f4ee93cf8ebf9a8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1f4ee93cf8ebf9a8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1f4ee93cf8ebf9a8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1f4ee93cf8ebf9a8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1f4ee93cf8ebf9a8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1f4ee93cf8ebf9a8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1f4ee93cf8ebf9a8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1f4ee93cf8ebf9a8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1f4ee93cf8ebf9a8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1f4ee93cf8ebf9a8)]
    fn reference_1f4ee93cf8ebf9a8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1f4ee93cf8ebf9a8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e0b8f769bd7eaf51(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E0B8F769BD7EAF51,
        GROUP_NAME,
        "count_rust_i_episodio_ep_cap_e0b8f769bd7eaf51"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e0b8f769bd7eaf51)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e0b8f769bd7eaf51)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e0b8f769bd7eaf51)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e0b8f769bd7eaf51)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e0b8f769bd7eaf51)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e0b8f769bd7eaf51)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e0b8f769bd7eaf51)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e0b8f769bd7eaf51)]
    #[bench::space_run(args = (8usize), setup = setup_native_e0b8f769bd7eaf51)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e0b8f769bd7eaf51)]
    #[bench::alternating(args = (10usize), setup = setup_native_e0b8f769bd7eaf51)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e0b8f769bd7eaf51)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e0b8f769bd7eaf51)]
    fn native_e0b8f769bd7eaf51(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e0b8f769bd7eaf51"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e0b8f769bd7eaf51(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E0B8F769BD7EAF51,
        GROUP_NAME,
        "count_rust_i_episodio_ep_cap_e0b8f769bd7eaf51"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e0b8f769bd7eaf51)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e0b8f769bd7eaf51)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e0b8f769bd7eaf51)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e0b8f769bd7eaf51)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e0b8f769bd7eaf51)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e0b8f769bd7eaf51)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e0b8f769bd7eaf51)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e0b8f769bd7eaf51)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e0b8f769bd7eaf51)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e0b8f769bd7eaf51)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e0b8f769bd7eaf51)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e0b8f769bd7eaf51)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e0b8f769bd7eaf51)]
    fn reference_e0b8f769bd7eaf51(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e0b8f769bd7eaf51"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5f403a8468075221(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5F403A8468075221,
        GROUP_NAME,
        "count_rust_i_reset_s_retry_5f403a8468075221"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5f403a8468075221)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5f403a8468075221)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5f403a8468075221)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5f403a8468075221)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5f403a8468075221)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5f403a8468075221)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5f403a8468075221)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5f403a8468075221)]
    #[bench::space_run(args = (8usize), setup = setup_native_5f403a8468075221)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5f403a8468075221)]
    #[bench::alternating(args = (10usize), setup = setup_native_5f403a8468075221)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5f403a8468075221)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5f403a8468075221)]
    fn native_5f403a8468075221(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5f403a8468075221"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5f403a8468075221(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5F403A8468075221,
        GROUP_NAME,
        "count_rust_i_reset_s_retry_5f403a8468075221"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5f403a8468075221)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5f403a8468075221)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5f403a8468075221)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5f403a8468075221)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5f403a8468075221)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5f403a8468075221)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5f403a8468075221)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5f403a8468075221)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5f403a8468075221)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5f403a8468075221)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5f403a8468075221)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5f403a8468075221)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5f403a8468075221)]
    fn reference_5f403a8468075221(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5f403a8468075221"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7357ddb22a7d7ebd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7357DDB22A7D7EBD,
        GROUP_NAME,
        "count_rust_a_za_z_w_7357ddb22a7d7ebd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7357ddb22a7d7ebd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7357ddb22a7d7ebd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7357ddb22a7d7ebd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7357ddb22a7d7ebd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7357ddb22a7d7ebd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7357ddb22a7d7ebd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7357ddb22a7d7ebd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7357ddb22a7d7ebd)]
    #[bench::space_run(args = (8usize), setup = setup_native_7357ddb22a7d7ebd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7357ddb22a7d7ebd)]
    #[bench::alternating(args = (10usize), setup = setup_native_7357ddb22a7d7ebd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7357ddb22a7d7ebd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7357ddb22a7d7ebd)]
    fn native_7357ddb22a7d7ebd(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7357ddb22a7d7ebd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7357ddb22a7d7ebd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7357DDB22A7D7EBD,
        GROUP_NAME,
        "count_rust_a_za_z_w_7357ddb22a7d7ebd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7357ddb22a7d7ebd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7357ddb22a7d7ebd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7357ddb22a7d7ebd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7357ddb22a7d7ebd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7357ddb22a7d7ebd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7357ddb22a7d7ebd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7357ddb22a7d7ebd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7357ddb22a7d7ebd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7357ddb22a7d7ebd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7357ddb22a7d7ebd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7357ddb22a7d7ebd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7357ddb22a7d7ebd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7357ddb22a7d7ebd)]
    fn reference_7357ddb22a7d7ebd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7357ddb22a7d7ebd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_340bac3cfaa98154(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_340BAC3CFAA98154,
        GROUP_NAME,
        "count_rust_src_href_s_s_340bac3cfaa98154"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_340bac3cfaa98154)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_340bac3cfaa98154)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_340bac3cfaa98154)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_340bac3cfaa98154)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_340bac3cfaa98154)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_340bac3cfaa98154)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_340bac3cfaa98154)]
    #[bench::zero_run(args = (7usize), setup = setup_native_340bac3cfaa98154)]
    #[bench::space_run(args = (8usize), setup = setup_native_340bac3cfaa98154)]
    #[bench::newline_run(args = (9usize), setup = setup_native_340bac3cfaa98154)]
    #[bench::alternating(args = (10usize), setup = setup_native_340bac3cfaa98154)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_340bac3cfaa98154)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_340bac3cfaa98154)]
    fn native_340bac3cfaa98154(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_340bac3cfaa98154"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_340bac3cfaa98154(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_340BAC3CFAA98154,
        GROUP_NAME,
        "count_rust_src_href_s_s_340bac3cfaa98154"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_340bac3cfaa98154)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_340bac3cfaa98154)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_340bac3cfaa98154)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_340bac3cfaa98154)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_340bac3cfaa98154)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_340bac3cfaa98154)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_340bac3cfaa98154)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_340bac3cfaa98154)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_340bac3cfaa98154)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_340bac3cfaa98154)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_340bac3cfaa98154)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_340bac3cfaa98154)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_340bac3cfaa98154)]
    fn reference_340bac3cfaa98154(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_340bac3cfaa98154"
        );
        std::hint::black_box(result)
    }
    fn setup_native_634be883587bc018(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_634BE883587BC018,
        GROUP_NAME,
        "count_rust_out_of_memory_memory_634be883587bc018"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_634be883587bc018)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_634be883587bc018)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_634be883587bc018)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_634be883587bc018)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_634be883587bc018)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_634be883587bc018)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_634be883587bc018)]
    #[bench::zero_run(args = (7usize), setup = setup_native_634be883587bc018)]
    #[bench::space_run(args = (8usize), setup = setup_native_634be883587bc018)]
    #[bench::newline_run(args = (9usize), setup = setup_native_634be883587bc018)]
    #[bench::alternating(args = (10usize), setup = setup_native_634be883587bc018)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_634be883587bc018)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_634be883587bc018)]
    fn native_634be883587bc018(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_634be883587bc018"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_634be883587bc018(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_634BE883587BC018,
        GROUP_NAME,
        "count_rust_out_of_memory_memory_634be883587bc018"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_634be883587bc018)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_634be883587bc018)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_634be883587bc018)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_634be883587bc018)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_634be883587bc018)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_634be883587bc018)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_634be883587bc018)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_634be883587bc018)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_634be883587bc018)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_634be883587bc018)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_634be883587bc018)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_634be883587bc018)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_634be883587bc018)]
    fn reference_634be883587bc018(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_634be883587bc018"
        );
        std::hint::black_box(result)
    }
    fn setup_native_96b2dcbb0d0a8222(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_96B2DCBB0D0A8222,
        GROUP_NAME,
        "count_rust_home_users_s_96b2dcbb0d0a8222"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_96b2dcbb0d0a8222)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_96b2dcbb0d0a8222)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_96b2dcbb0d0a8222)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_96b2dcbb0d0a8222)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_96b2dcbb0d0a8222)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_96b2dcbb0d0a8222)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_96b2dcbb0d0a8222)]
    #[bench::zero_run(args = (7usize), setup = setup_native_96b2dcbb0d0a8222)]
    #[bench::space_run(args = (8usize), setup = setup_native_96b2dcbb0d0a8222)]
    #[bench::newline_run(args = (9usize), setup = setup_native_96b2dcbb0d0a8222)]
    #[bench::alternating(args = (10usize), setup = setup_native_96b2dcbb0d0a8222)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_96b2dcbb0d0a8222)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_96b2dcbb0d0a8222)]
    fn native_96b2dcbb0d0a8222(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_96b2dcbb0d0a8222"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_96b2dcbb0d0a8222(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_96B2DCBB0D0A8222,
        GROUP_NAME,
        "count_rust_home_users_s_96b2dcbb0d0a8222"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_96b2dcbb0d0a8222)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_96b2dcbb0d0a8222)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_96b2dcbb0d0a8222)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_96b2dcbb0d0a8222)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_96b2dcbb0d0a8222)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_96b2dcbb0d0a8222)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_96b2dcbb0d0a8222)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_96b2dcbb0d0a8222)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_96b2dcbb0d0a8222)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_96b2dcbb0d0a8222)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_96b2dcbb0d0a8222)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_96b2dcbb0d0a8222)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_96b2dcbb0d0a8222)]
    fn reference_96b2dcbb0d0a8222(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_96b2dcbb0d0a8222"
        );
        std::hint::black_box(result)
    }
    fn setup_native_46bf03b7e1c7f920(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_46BF03B7E1C7F920,
        GROUP_NAME,
        "count_rust_i_s_no_s_46bf03b7e1c7f920"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_46bf03b7e1c7f920)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_46bf03b7e1c7f920)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_46bf03b7e1c7f920)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_46bf03b7e1c7f920)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_46bf03b7e1c7f920)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_46bf03b7e1c7f920)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_46bf03b7e1c7f920)]
    #[bench::zero_run(args = (7usize), setup = setup_native_46bf03b7e1c7f920)]
    #[bench::space_run(args = (8usize), setup = setup_native_46bf03b7e1c7f920)]
    #[bench::newline_run(args = (9usize), setup = setup_native_46bf03b7e1c7f920)]
    #[bench::alternating(args = (10usize), setup = setup_native_46bf03b7e1c7f920)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_46bf03b7e1c7f920)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_46bf03b7e1c7f920)]
    fn native_46bf03b7e1c7f920(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_46bf03b7e1c7f920"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_46bf03b7e1c7f920(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_46BF03B7E1C7F920,
        GROUP_NAME,
        "count_rust_i_s_no_s_46bf03b7e1c7f920"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_46bf03b7e1c7f920)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_46bf03b7e1c7f920)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_46bf03b7e1c7f920)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_46bf03b7e1c7f920)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_46bf03b7e1c7f920)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_46bf03b7e1c7f920)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_46bf03b7e1c7f920)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_46bf03b7e1c7f920)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_46bf03b7e1c7f920)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_46bf03b7e1c7f920)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_46bf03b7e1c7f920)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_46bf03b7e1c7f920)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_46bf03b7e1c7f920)]
    fn reference_46bf03b7e1c7f920(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_46bf03b7e1c7f920"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3677591835530b47(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3677591835530B47,
        GROUP_NAME,
        "count_rust_name_s_email_name_3677591835530b47"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3677591835530b47)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3677591835530b47)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3677591835530b47)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3677591835530b47)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3677591835530b47)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3677591835530b47)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3677591835530b47)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3677591835530b47)]
    #[bench::space_run(args = (8usize), setup = setup_native_3677591835530b47)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3677591835530b47)]
    #[bench::alternating(args = (10usize), setup = setup_native_3677591835530b47)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3677591835530b47)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3677591835530b47)]
    fn native_3677591835530b47(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3677591835530b47"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3677591835530b47(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3677591835530B47,
        GROUP_NAME,
        "count_rust_name_s_email_name_3677591835530b47"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3677591835530b47)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3677591835530b47)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3677591835530b47)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3677591835530b47)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3677591835530b47)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3677591835530b47)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3677591835530b47)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3677591835530b47)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3677591835530b47)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3677591835530b47)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3677591835530b47)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3677591835530b47)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3677591835530b47)]
    fn reference_3677591835530b47(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3677591835530b47"
        );
        std::hint::black_box(result)
    }
    fn setup_native_45589771e68de16d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_45589771E68DE16D,
        GROUP_NAME,
        "count_rust_target_build_target_build_45589771e68de16d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_45589771e68de16d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_45589771e68de16d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_45589771e68de16d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_45589771e68de16d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_45589771e68de16d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_45589771e68de16d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_45589771e68de16d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_45589771e68de16d)]
    #[bench::space_run(args = (8usize), setup = setup_native_45589771e68de16d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_45589771e68de16d)]
    #[bench::alternating(args = (10usize), setup = setup_native_45589771e68de16d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_45589771e68de16d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_45589771e68de16d)]
    fn native_45589771e68de16d(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_45589771e68de16d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_45589771e68de16d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_45589771E68DE16D,
        GROUP_NAME,
        "count_rust_target_build_target_build_45589771e68de16d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_45589771e68de16d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_45589771e68de16d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_45589771e68de16d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_45589771e68de16d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_45589771e68de16d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_45589771e68de16d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_45589771e68de16d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_45589771e68de16d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_45589771e68de16d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_45589771e68de16d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_45589771e68de16d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_45589771e68de16d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_45589771e68de16d)]
    fn reference_45589771e68de16d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_45589771e68de16d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_841af01c8e6bea7e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_841AF01C8E6BEA7E,
        GROUP_NAME,
        "count_rust_notmatched_d_4_d_841af01c8e6bea7e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_841af01c8e6bea7e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_841af01c8e6bea7e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_841af01c8e6bea7e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_841af01c8e6bea7e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_841af01c8e6bea7e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_841af01c8e6bea7e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_841af01c8e6bea7e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_841af01c8e6bea7e)]
    #[bench::space_run(args = (8usize), setup = setup_native_841af01c8e6bea7e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_841af01c8e6bea7e)]
    #[bench::alternating(args = (10usize), setup = setup_native_841af01c8e6bea7e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_841af01c8e6bea7e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_841af01c8e6bea7e)]
    fn native_841af01c8e6bea7e(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_841af01c8e6bea7e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_841af01c8e6bea7e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_841AF01C8E6BEA7E,
        GROUP_NAME,
        "count_rust_notmatched_d_4_d_841af01c8e6bea7e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_841af01c8e6bea7e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_841af01c8e6bea7e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_841af01c8e6bea7e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_841af01c8e6bea7e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_841af01c8e6bea7e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_841af01c8e6bea7e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_841af01c8e6bea7e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_841af01c8e6bea7e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_841af01c8e6bea7e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_841af01c8e6bea7e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_841af01c8e6bea7e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_841af01c8e6bea7e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_841af01c8e6bea7e)]
    fn reference_841af01c8e6bea7e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_841af01c8e6bea7e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1db72b96bd34b33b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_1DB72B96BD34B33B, GROUP_NAME, "count_rust_s_1db72b96bd34b33b")]
    #[bench::empty(args = (0usize), setup = setup_native_1db72b96bd34b33b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1db72b96bd34b33b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1db72b96bd34b33b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1db72b96bd34b33b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1db72b96bd34b33b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1db72b96bd34b33b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1db72b96bd34b33b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1db72b96bd34b33b)]
    #[bench::space_run(args = (8usize), setup = setup_native_1db72b96bd34b33b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1db72b96bd34b33b)]
    #[bench::alternating(args = (10usize), setup = setup_native_1db72b96bd34b33b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1db72b96bd34b33b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1db72b96bd34b33b)]
    fn native_1db72b96bd34b33b(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1db72b96bd34b33b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1db72b96bd34b33b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1DB72B96BD34B33B,
        GROUP_NAME,
        "count_rust_s_1db72b96bd34b33b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1db72b96bd34b33b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1db72b96bd34b33b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1db72b96bd34b33b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1db72b96bd34b33b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1db72b96bd34b33b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1db72b96bd34b33b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1db72b96bd34b33b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1db72b96bd34b33b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1db72b96bd34b33b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1db72b96bd34b33b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1db72b96bd34b33b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1db72b96bd34b33b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1db72b96bd34b33b)]
    fn reference_1db72b96bd34b33b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1db72b96bd34b33b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6c9cee9961c5d69e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6C9CEE9961C5D69E,
        GROUP_NAME,
        "count_rust_i_does_not_exist_6c9cee9961c5d69e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6c9cee9961c5d69e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6c9cee9961c5d69e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6c9cee9961c5d69e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6c9cee9961c5d69e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6c9cee9961c5d69e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6c9cee9961c5d69e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6c9cee9961c5d69e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6c9cee9961c5d69e)]
    #[bench::space_run(args = (8usize), setup = setup_native_6c9cee9961c5d69e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6c9cee9961c5d69e)]
    #[bench::alternating(args = (10usize), setup = setup_native_6c9cee9961c5d69e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6c9cee9961c5d69e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6c9cee9961c5d69e)]
    fn native_6c9cee9961c5d69e(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6c9cee9961c5d69e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6c9cee9961c5d69e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6C9CEE9961C5D69E,
        GROUP_NAME,
        "count_rust_i_does_not_exist_6c9cee9961c5d69e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6c9cee9961c5d69e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6c9cee9961c5d69e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6c9cee9961c5d69e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6c9cee9961c5d69e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6c9cee9961c5d69e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6c9cee9961c5d69e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6c9cee9961c5d69e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6c9cee9961c5d69e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6c9cee9961c5d69e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6c9cee9961c5d69e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6c9cee9961c5d69e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6c9cee9961c5d69e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6c9cee9961c5d69e)]
    fn reference_6c9cee9961c5d69e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6c9cee9961c5d69e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e0373685f5308578(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E0373685F5308578,
        GROUP_NAME,
        "count_rust_use_memo_wuse_a_e0373685f5308578"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e0373685f5308578)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e0373685f5308578)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e0373685f5308578)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e0373685f5308578)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e0373685f5308578)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e0373685f5308578)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e0373685f5308578)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e0373685f5308578)]
    #[bench::space_run(args = (8usize), setup = setup_native_e0373685f5308578)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e0373685f5308578)]
    #[bench::alternating(args = (10usize), setup = setup_native_e0373685f5308578)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e0373685f5308578)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e0373685f5308578)]
    fn native_e0373685f5308578(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e0373685f5308578"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e0373685f5308578(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E0373685F5308578,
        GROUP_NAME,
        "count_rust_use_memo_wuse_a_e0373685f5308578"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e0373685f5308578)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e0373685f5308578)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e0373685f5308578)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e0373685f5308578)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e0373685f5308578)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e0373685f5308578)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e0373685f5308578)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e0373685f5308578)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e0373685f5308578)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e0373685f5308578)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e0373685f5308578)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e0373685f5308578)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e0373685f5308578)]
    fn reference_e0373685f5308578(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e0373685f5308578"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b2aa4fee4321340d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_B2AA4FEE4321340D, GROUP_NAME, "count_rust_s_b2aa4fee4321340d")]
    #[bench::empty(args = (0usize), setup = setup_native_b2aa4fee4321340d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b2aa4fee4321340d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b2aa4fee4321340d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b2aa4fee4321340d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b2aa4fee4321340d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b2aa4fee4321340d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b2aa4fee4321340d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b2aa4fee4321340d)]
    #[bench::space_run(args = (8usize), setup = setup_native_b2aa4fee4321340d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b2aa4fee4321340d)]
    #[bench::alternating(args = (10usize), setup = setup_native_b2aa4fee4321340d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b2aa4fee4321340d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b2aa4fee4321340d)]
    fn native_b2aa4fee4321340d(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b2aa4fee4321340d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b2aa4fee4321340d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B2AA4FEE4321340D,
        GROUP_NAME,
        "count_rust_s_b2aa4fee4321340d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b2aa4fee4321340d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b2aa4fee4321340d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b2aa4fee4321340d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b2aa4fee4321340d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b2aa4fee4321340d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b2aa4fee4321340d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b2aa4fee4321340d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b2aa4fee4321340d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b2aa4fee4321340d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b2aa4fee4321340d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b2aa4fee4321340d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b2aa4fee4321340d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b2aa4fee4321340d)]
    fn reference_b2aa4fee4321340d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b2aa4fee4321340d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f3071bfd8c8e2e54(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F3071BFD8C8E2E54,
        GROUP_NAME,
        "count_rust_from_import_require_f3071bfd8c8e2e54"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f3071bfd8c8e2e54)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f3071bfd8c8e2e54)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f3071bfd8c8e2e54)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f3071bfd8c8e2e54)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f3071bfd8c8e2e54)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f3071bfd8c8e2e54)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f3071bfd8c8e2e54)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f3071bfd8c8e2e54)]
    #[bench::space_run(args = (8usize), setup = setup_native_f3071bfd8c8e2e54)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f3071bfd8c8e2e54)]
    #[bench::alternating(args = (10usize), setup = setup_native_f3071bfd8c8e2e54)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f3071bfd8c8e2e54)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f3071bfd8c8e2e54)]
    fn native_f3071bfd8c8e2e54(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f3071bfd8c8e2e54"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f3071bfd8c8e2e54(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F3071BFD8C8E2E54,
        GROUP_NAME,
        "count_rust_from_import_require_f3071bfd8c8e2e54"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f3071bfd8c8e2e54)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f3071bfd8c8e2e54)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f3071bfd8c8e2e54)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f3071bfd8c8e2e54)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f3071bfd8c8e2e54)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f3071bfd8c8e2e54)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f3071bfd8c8e2e54)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f3071bfd8c8e2e54)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f3071bfd8c8e2e54)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f3071bfd8c8e2e54)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f3071bfd8c8e2e54)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f3071bfd8c8e2e54)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f3071bfd8c8e2e54)]
    fn reference_f3071bfd8c8e2e54(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f3071bfd8c8e2e54"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ca8f1c1f8d79fd30(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CA8F1C1F8D79FD30,
        GROUP_NAME,
        "count_rust_pattern_ca8f1c1f8d79fd30"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ca8f1c1f8d79fd30)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ca8f1c1f8d79fd30)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ca8f1c1f8d79fd30)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ca8f1c1f8d79fd30)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ca8f1c1f8d79fd30)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ca8f1c1f8d79fd30)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ca8f1c1f8d79fd30)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ca8f1c1f8d79fd30)]
    #[bench::space_run(args = (8usize), setup = setup_native_ca8f1c1f8d79fd30)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ca8f1c1f8d79fd30)]
    #[bench::alternating(args = (10usize), setup = setup_native_ca8f1c1f8d79fd30)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ca8f1c1f8d79fd30)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ca8f1c1f8d79fd30)]
    fn native_ca8f1c1f8d79fd30(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ca8f1c1f8d79fd30"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ca8f1c1f8d79fd30(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CA8F1C1F8D79FD30,
        GROUP_NAME,
        "count_rust_pattern_ca8f1c1f8d79fd30"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ca8f1c1f8d79fd30)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ca8f1c1f8d79fd30)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ca8f1c1f8d79fd30)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ca8f1c1f8d79fd30)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ca8f1c1f8d79fd30)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ca8f1c1f8d79fd30)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ca8f1c1f8d79fd30)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ca8f1c1f8d79fd30)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ca8f1c1f8d79fd30)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ca8f1c1f8d79fd30)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ca8f1c1f8d79fd30)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ca8f1c1f8d79fd30)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ca8f1c1f8d79fd30)]
    fn reference_ca8f1c1f8d79fd30(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ca8f1c1f8d79fd30"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c31ae912c230b328(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C31AE912C230B328,
        GROUP_NAME,
        "count_rust_m_n_n_n_c31ae912c230b328"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c31ae912c230b328)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c31ae912c230b328)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c31ae912c230b328)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c31ae912c230b328)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c31ae912c230b328)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c31ae912c230b328)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c31ae912c230b328)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c31ae912c230b328)]
    #[bench::space_run(args = (8usize), setup = setup_native_c31ae912c230b328)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c31ae912c230b328)]
    #[bench::alternating(args = (10usize), setup = setup_native_c31ae912c230b328)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c31ae912c230b328)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c31ae912c230b328)]
    fn native_c31ae912c230b328(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c31ae912c230b328"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c31ae912c230b328(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C31AE912C230B328,
        GROUP_NAME,
        "count_rust_m_n_n_n_c31ae912c230b328"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c31ae912c230b328)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c31ae912c230b328)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c31ae912c230b328)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c31ae912c230b328)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c31ae912c230b328)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c31ae912c230b328)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c31ae912c230b328)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c31ae912c230b328)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c31ae912c230b328)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c31ae912c230b328)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c31ae912c230b328)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c31ae912c230b328)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c31ae912c230b328)]
    fn reference_c31ae912c230b328(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c31ae912c230b328"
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
                criterion::BenchmarkId::new(NATIVE_EBF96F5F9392F106.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ebf96f5f9392f106(regime);
                    bencher.iter(|| native_ebf96f5f9392f106(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EBF96F5F9392F106.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ebf96f5f9392f106(regime);
                    bencher.iter(|| reference_ebf96f5f9392f106(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C08E6E58458AE93E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c08e6e58458ae93e(regime);
                    bencher.iter(|| native_c08e6e58458ae93e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C08E6E58458AE93E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c08e6e58458ae93e(regime);
                    bencher.iter(|| reference_c08e6e58458ae93e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DD587C2E0611E4B1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dd587c2e0611e4b1(regime);
                    bencher.iter(|| native_dd587c2e0611e4b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DD587C2E0611E4B1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dd587c2e0611e4b1(regime);
                    bencher.iter(|| reference_dd587c2e0611e4b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3F04873DBE9A66D7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3f04873dbe9a66d7(regime);
                    bencher.iter(|| native_3f04873dbe9a66d7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3F04873DBE9A66D7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3f04873dbe9a66d7(regime);
                    bencher.iter(|| reference_3f04873dbe9a66d7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CD8573C279F0E898.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cd8573c279f0e898(regime);
                    bencher.iter(|| native_cd8573c279f0e898(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CD8573C279F0E898.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cd8573c279f0e898(regime);
                    bencher.iter(|| reference_cd8573c279f0e898(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6A56CA188991DF8E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6a56ca188991df8e(regime);
                    bencher.iter(|| native_6a56ca188991df8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6A56CA188991DF8E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6a56ca188991df8e(regime);
                    bencher.iter(|| reference_6a56ca188991df8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E5499EE05511542F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e5499ee05511542f(regime);
                    bencher.iter(|| native_e5499ee05511542f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E5499EE05511542F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e5499ee05511542f(regime);
                    bencher.iter(|| reference_e5499ee05511542f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D957E24E1F9BE86A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d957e24e1f9be86a(regime);
                    bencher.iter(|| native_d957e24e1f9be86a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D957E24E1F9BE86A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d957e24e1f9be86a(regime);
                    bencher.iter(|| reference_d957e24e1f9be86a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_64F7C0CD03D9E25D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_64f7c0cd03d9e25d(regime);
                    bencher.iter(|| native_64f7c0cd03d9e25d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_64F7C0CD03D9E25D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_64f7c0cd03d9e25d(regime);
                    bencher.iter(|| reference_64f7c0cd03d9e25d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_15BC2948377E0A20.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_15bc2948377e0a20(regime);
                    bencher.iter(|| native_15bc2948377e0a20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_15BC2948377E0A20.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_15bc2948377e0a20(regime);
                    bencher.iter(|| reference_15bc2948377e0a20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_72DF390B28E08754.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_72df390b28e08754(regime);
                    bencher.iter(|| native_72df390b28e08754(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_72DF390B28E08754.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_72df390b28e08754(regime);
                    bencher.iter(|| reference_72df390b28e08754(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CCD639125CAFCAAC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ccd639125cafcaac(regime);
                    bencher.iter(|| native_ccd639125cafcaac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CCD639125CAFCAAC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ccd639125cafcaac(regime);
                    bencher.iter(|| reference_ccd639125cafcaac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0EA9E2E7C09C583C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0ea9e2e7c09c583c(regime);
                    bencher.iter(|| native_0ea9e2e7c09c583c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0EA9E2E7C09C583C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0ea9e2e7c09c583c(regime);
                    bencher.iter(|| reference_0ea9e2e7c09c583c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_13FEE5A8BE7AA65B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_13fee5a8be7aa65b(regime);
                    bencher.iter(|| native_13fee5a8be7aa65b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_13FEE5A8BE7AA65B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_13fee5a8be7aa65b(regime);
                    bencher.iter(|| reference_13fee5a8be7aa65b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1F4EE93CF8EBF9A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1f4ee93cf8ebf9a8(regime);
                    bencher.iter(|| native_1f4ee93cf8ebf9a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1F4EE93CF8EBF9A8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1f4ee93cf8ebf9a8(regime);
                    bencher.iter(|| reference_1f4ee93cf8ebf9a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E0B8F769BD7EAF51.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e0b8f769bd7eaf51(regime);
                    bencher.iter(|| native_e0b8f769bd7eaf51(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E0B8F769BD7EAF51.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e0b8f769bd7eaf51(regime);
                    bencher.iter(|| reference_e0b8f769bd7eaf51(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5F403A8468075221.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5f403a8468075221(regime);
                    bencher.iter(|| native_5f403a8468075221(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5F403A8468075221.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5f403a8468075221(regime);
                    bencher.iter(|| reference_5f403a8468075221(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7357DDB22A7D7EBD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7357ddb22a7d7ebd(regime);
                    bencher.iter(|| native_7357ddb22a7d7ebd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7357DDB22A7D7EBD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7357ddb22a7d7ebd(regime);
                    bencher.iter(|| reference_7357ddb22a7d7ebd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_340BAC3CFAA98154.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_340bac3cfaa98154(regime);
                    bencher.iter(|| native_340bac3cfaa98154(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_340BAC3CFAA98154.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_340bac3cfaa98154(regime);
                    bencher.iter(|| reference_340bac3cfaa98154(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_634BE883587BC018.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_634be883587bc018(regime);
                    bencher.iter(|| native_634be883587bc018(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_634BE883587BC018.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_634be883587bc018(regime);
                    bencher.iter(|| reference_634be883587bc018(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_96B2DCBB0D0A8222.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_96b2dcbb0d0a8222(regime);
                    bencher.iter(|| native_96b2dcbb0d0a8222(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_96B2DCBB0D0A8222.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_96b2dcbb0d0a8222(regime);
                    bencher.iter(|| reference_96b2dcbb0d0a8222(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_46BF03B7E1C7F920.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_46bf03b7e1c7f920(regime);
                    bencher.iter(|| native_46bf03b7e1c7f920(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_46BF03B7E1C7F920.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_46bf03b7e1c7f920(regime);
                    bencher.iter(|| reference_46bf03b7e1c7f920(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3677591835530B47.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3677591835530b47(regime);
                    bencher.iter(|| native_3677591835530b47(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3677591835530B47.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3677591835530b47(regime);
                    bencher.iter(|| reference_3677591835530b47(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_45589771E68DE16D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_45589771e68de16d(regime);
                    bencher.iter(|| native_45589771e68de16d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_45589771E68DE16D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_45589771e68de16d(regime);
                    bencher.iter(|| reference_45589771e68de16d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_841AF01C8E6BEA7E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_841af01c8e6bea7e(regime);
                    bencher.iter(|| native_841af01c8e6bea7e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_841AF01C8E6BEA7E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_841af01c8e6bea7e(regime);
                    bencher.iter(|| reference_841af01c8e6bea7e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1DB72B96BD34B33B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1db72b96bd34b33b(regime);
                    bencher.iter(|| native_1db72b96bd34b33b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1DB72B96BD34B33B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1db72b96bd34b33b(regime);
                    bencher.iter(|| reference_1db72b96bd34b33b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6C9CEE9961C5D69E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6c9cee9961c5d69e(regime);
                    bencher.iter(|| native_6c9cee9961c5d69e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6C9CEE9961C5D69E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6c9cee9961c5d69e(regime);
                    bencher.iter(|| reference_6c9cee9961c5d69e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E0373685F5308578.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e0373685f5308578(regime);
                    bencher.iter(|| native_e0373685f5308578(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E0373685F5308578.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e0373685f5308578(regime);
                    bencher.iter(|| reference_e0373685f5308578(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B2AA4FEE4321340D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b2aa4fee4321340d(regime);
                    bencher.iter(|| native_b2aa4fee4321340d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B2AA4FEE4321340D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b2aa4fee4321340d(regime);
                    bencher.iter(|| reference_b2aa4fee4321340d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F3071BFD8C8E2E54.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f3071bfd8c8e2e54(regime);
                    bencher.iter(|| native_f3071bfd8c8e2e54(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F3071BFD8C8E2E54.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f3071bfd8c8e2e54(regime);
                    bencher.iter(|| reference_f3071bfd8c8e2e54(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CA8F1C1F8D79FD30.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ca8f1c1f8d79fd30(regime);
                    bencher.iter(|| native_ca8f1c1f8d79fd30(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CA8F1C1F8D79FD30.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ca8f1c1f8d79fd30(regime);
                    bencher.iter(|| reference_ca8f1c1f8d79fd30(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C31AE912C230B328.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c31ae912c230b328(regime);
                    bencher.iter(|| native_c31ae912c230b328(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C31AE912C230B328.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c31ae912c230b328(regime);
                    bencher.iter(|| reference_c31ae912c230b328(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_EBF96F5F9392F106 , REFERENCE_EBF96F5F9392F106 , NATIVE_C08E6E58458AE93E , REFERENCE_C08E6E58458AE93E , NATIVE_DD587C2E0611E4B1 , REFERENCE_DD587C2E0611E4B1 , NATIVE_3F04873DBE9A66D7 , REFERENCE_3F04873DBE9A66D7 , NATIVE_CD8573C279F0E898 , REFERENCE_CD8573C279F0E898 , NATIVE_6A56CA188991DF8E , REFERENCE_6A56CA188991DF8E , NATIVE_E5499EE05511542F , REFERENCE_E5499EE05511542F , NATIVE_D957E24E1F9BE86A , REFERENCE_D957E24E1F9BE86A , NATIVE_64F7C0CD03D9E25D , REFERENCE_64F7C0CD03D9E25D , NATIVE_15BC2948377E0A20 , REFERENCE_15BC2948377E0A20 , NATIVE_72DF390B28E08754 , REFERENCE_72DF390B28E08754 , NATIVE_CCD639125CAFCAAC , REFERENCE_CCD639125CAFCAAC , NATIVE_0EA9E2E7C09C583C , REFERENCE_0EA9E2E7C09C583C , NATIVE_13FEE5A8BE7AA65B , REFERENCE_13FEE5A8BE7AA65B , NATIVE_1F4EE93CF8EBF9A8 , REFERENCE_1F4EE93CF8EBF9A8 , NATIVE_E0B8F769BD7EAF51 , REFERENCE_E0B8F769BD7EAF51 , NATIVE_5F403A8468075221 , REFERENCE_5F403A8468075221 , NATIVE_7357DDB22A7D7EBD , REFERENCE_7357DDB22A7D7EBD , NATIVE_340BAC3CFAA98154 , REFERENCE_340BAC3CFAA98154 , NATIVE_634BE883587BC018 , REFERENCE_634BE883587BC018 , NATIVE_96B2DCBB0D0A8222 , REFERENCE_96B2DCBB0D0A8222 , NATIVE_46BF03B7E1C7F920 , REFERENCE_46BF03B7E1C7F920 , NATIVE_3677591835530B47 , REFERENCE_3677591835530B47 , NATIVE_45589771E68DE16D , REFERENCE_45589771E68DE16D , NATIVE_841AF01C8E6BEA7E , REFERENCE_841AF01C8E6BEA7E , NATIVE_1DB72B96BD34B33B , REFERENCE_1DB72B96BD34B33B , NATIVE_6C9CEE9961C5D69E , REFERENCE_6C9CEE9961C5D69E , NATIVE_E0373685F5308578 , REFERENCE_E0373685F5308578 , NATIVE_B2AA4FEE4321340D , REFERENCE_B2AA4FEE4321340D , NATIVE_F3071BFD8C8E2E54 , REFERENCE_F3071BFD8C8E2E54 , NATIVE_CA8F1C1F8D79FD30 , REFERENCE_CA8F1C1F8D79FD30 , NATIVE_C31AE912C230B328 , REFERENCE_C31AE912C230B328] , } , } ,);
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
