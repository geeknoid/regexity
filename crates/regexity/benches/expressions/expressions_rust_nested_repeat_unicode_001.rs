//! Count workloads for related rust expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_rust_nested_repeat_unicode_001";
regexity::regex!(Native0, "\"(\\w+::)+(\\w+)\"", dialect = Rust);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Native1,
    "at\\s+(\\d{1,2})(?::(\\d{2}))?\\s*(am|pm)?",
    dialect = Rust
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Native2,
    "ssh\\s+(?:-\\w+\\s+\\S+\\s+)*(?:\\S+@)?([a-zA-Z0-9][\\w.-]+)",
    dialect = Rust
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Native3,
    "every\\s+day\\s+at\\s+(\\d{1,2})(?::(\\d{2}))?\\s*(am|pm)?",
    dialect = Rust
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Native4,
    "docker\\s+(?:push|login)\\s+(?:--[^\\s]+\\s+)*([^\\s'\"]+)",
    dialect = Rust
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Native5,
    "/(?:[^\\\\/\\[\\n\\r]|\\\\.|\\[(?:[^\\]\\\\\\n\\r]|\\\\.)*\\])+/[A-Za-z]*",
    dialect = Rust
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Native6,
    "M\\(\\s*(\\w+)\\s*,\\s*(0x[0-9a-fA-F]+)(?:[uUlL]+)?\\s*,",
    dialect = Rust
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Native7,
    "<CURSOR:\\s*(?<module>(?:[\\S--.]+\\.)*)(?<symbol>[\\S--.]+)>",
    dialect = Rust
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Native8,
    "@RequestMapping\\(\\s*(?:(?:path|value)\\s*=\\s*)?\"([^\"]+)\"\\s*\\)",
    dialect = Rust
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Native9,
    "(?s)<script(\\s[^>]*)?>(.*?)</script>",
    dialect = Rust
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Native10,
    "backtrace( with (\\d+) frames)? \\((\\d+)\\)",
    dialect = Rust
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Native11,
    "<sup class=\"footnote-reference\"( id=\\s*.*?)?><a href=\\s*.*?>\\s*.*?</a></sup>",
    dialect = Rust
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Native12,
    " -(V:)?(\\d).(\\d+)-?(arm)?(\\d*)\\s*\\*?\\s*(.*)?",
    dialect = Rust
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Native13,
    "<(?:[\\w-]+:)?(?:Main)?ClosedCaption(?:\\s[^>]*)?>([\\s\\S]*?)</(?:[\\w-]+:)?(?:Main)?ClosedCaption>",
    dialect = Rust
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Native14,
    "<(?:[\\w-]+:)?MainSound(?:\\s[^>]*)?>([\\s\\S]*?)</(?:[\\w-]+:)?MainSound>",
    dialect = Rust
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Native15,
    "<(?:[\\w-]+:)?MainStereoscopicPicture(?:\\s[^>]*)?>([\\s\\S]*?)</(?:[\\w-]+:)?MainStereoscopicPicture>",
    dialect = Rust
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Native16,
    "<(?:[\\w-]+:)?AuxData(?:\\s[^>]*)?>([\\s\\S]*?)</(?:[\\w-]+:)?AuxData>",
    dialect = Rust
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Native17,
    "<(?:[\\w-]+:)?MainSubtitle(?:\\s[^>]*)?>([\\s\\S]*?)</(?:[\\w-]+:)?MainSubtitle>",
    dialect = Rust
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Native18,
    "<(?:[\\w-]+:)?CompositionMetadataAsset(?:\\s[^>]*)?>([\\s\\S]*?)</(?:[\\w-]+:)?CompositionMetadataAsset>",
    dialect = Rust
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Native19,
    "<(?:[\\w-]+:)?(?:MainSound|MainAudio)(?:\\s[^>]*)?>([\\s\\S]*?)</(?:[\\w-]+:)?(?:MainSound|MainAudio)>",
    dialect = Rust
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Native20,
    "<(?:[\\w-]+:)?(?:MainPicture|MainImage|MainStereoscopicPicture)(?:\\s[^>]*)?>([\\s\\S]*?)</(?:[\\w-]+:)?(?:MainPicture|MainImage|MainStereoscopicPicture)>",
    dialect = Rust
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Native21,
    "<(?:[\\w-]+:)?(?:MainPicture|MainSound|MainSubtitle|MainStereoscopicPicture|(?:Main)?ClosedCaption|MainImage|AuxData)(?:\\s[^>]*)?>([\\s\\S]*?)</(?:[\\w-]+:)?(?:MainPicture|MainSound|MainSubtitle|MainStereoscopicPicture|(?:Main)?ClosedCaption|MainImage|AuxData)>",
    dialect = Rust
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Native22, "<script(?:.*type=\"(.*)\")?.*?>", dialect = Rust);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Native23,
    "<template(?:.*lang=\"(.*)\")?.*?>",
    dialect = Rust
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Native24, "<style(?:.*lang=\"(.*)\")?.*?>", dialect = Rust);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Native25,
    "\\\\transclude(?:\\[([^\\]]+)\\])?\\{([^}]+)\\}",
    dialect = Rust
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Native26,
    "//(?:\\[(?P<revs>[\\w\\-,]+)])?~(?P<adjust>\\?|\\||[v\\^]*)",
    dialect = Rust
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Native27,
    "https?://openhm\\.xyz/[A-Za-z0-9_-]+(?:\\?[\\w\\d./\\?=%\\-&:+@~!,;]*)?(?:#[\\w\\d./\\?=%\\-&:+@~!,;]*)?",
    dialect = Rust
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Native28, "(?:go\\s)(\\d+(\\.\\d+)+)", dialect = Rust);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Native29,
    "<svg\\s([^>\"']|\"[^\"]*\"|'[^']*')*>",
    dialect = Rust
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Native30,
    "(?s)@(?:(?:Get|Post|Put|Patch|Delete)Mapping|RequestMapping)\\(\\s*(?:(?:path|value)\\s*=\\s*)?\"([^\"]+)\"\\s*\\)(?:\\s*@[A-Za-z_.]+(?:\\([^)]*\\))?)*\\s*(?:(?:public|private|protected|internal|open|override|suspend|inline|tailrec|actual|expect)\\s+)*fun\\s+([A-Za-z_][A-Za-z0-9_]*)\\s*\\(",
    dialect = Rust
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Native31,
    "<(?:MainPicture|MainStereoscopicPicture|MainImage)(?:\\s[^>]*)?>([\\s\\S]*?)</(?:MainPicture|MainStereoscopicPicture|MainImage)>",
    dialect = Rust
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 14408usize,
        id: "a9f9bc3e7daaca42",
        pattern: "\"(\\w+::)+(\\w+)\"",
        engine: "Rust regex",
        url: "https://github.com/dreamerinsgp/anchor_new/blob/3fd1d6c9a880d8329a102a36873975208eb0ed9c/idl/src/build.rs#L305",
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
        index: 14838usize,
        id: "fc58739fd7f0c7ae",
        pattern: "at\\s+(\\d{1,2})(?::(\\d{2}))?\\s*(am|pm)?",
        engine: "Rust regex",
        url: "https://github.com/knap-ai/knapsack_desktop/blob/56ce54e45ab0011dfa45474876abdcd1b61b0b90/src/src-tauri/src/clawd/browser.rs#L2889",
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
        index: 14161usize,
        id: "a1729d520dcd69f5",
        pattern: "ssh\\s+(?:-\\w+\\s+\\S+\\s+)*(?:\\S+@)?([a-zA-Z0-9][\\w.-]+)",
        engine: "Rust regex",
        url: "https://github.com/aaif-goose/goose/blob/8ae4e4ba02836529790f47109b8785e8b42843a7/crates/goose/src/security/egress_inspector.rs#L116",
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
        index: 14837usize,
        id: "46e40f9f19f82271",
        pattern: "every\\s+day\\s+at\\s+(\\d{1,2})(?::(\\d{2}))?\\s*(am|pm)?",
        engine: "Rust regex",
        url: "https://github.com/knap-ai/knapsack_desktop/blob/56ce54e45ab0011dfa45474876abdcd1b61b0b90/src/src-tauri/src/clawd/browser.rs#L2842",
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
        index: 14162usize,
        id: "9d6aa4cea25ea298",
        pattern: "docker\\s+(?:push|login)\\s+(?:--[^\\s]+\\s+)*([^\\s'\"]+)",
        engine: "Rust regex",
        url: "https://github.com/aaif-goose/goose/blob/8ae4e4ba02836529790f47109b8785e8b42843a7/crates/goose/src/security/egress_inspector.rs#L131",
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
        index: 14154usize,
        id: "24b2f5685d712dd1",
        pattern: "/(?:[^\\\\/\\[\\n\\r]|\\\\.|\\[(?:[^\\]\\\\\\n\\r]|\\\\.)*\\])+/[A-Za-z]*",
        engine: "Rust regex",
        url: "https://github.com/vercel/next.js/blob/7421a868ad7eb878efcaa27cbc280b39e72ed757/crates/next-code-frame/src/highlight.rs#L673",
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
        index: 14074usize,
        id: "42e94e2d1a4cecdd",
        pattern: "M\\(\\s*(\\w+)\\s*,\\s*(0x[0-9a-fA-F]+)(?:[uUlL]+)?\\s*,",
        engine: "Rust regex",
        url: "https://github.com/LadybirdBrowser/ladybird/blob/b72af2fa3e412dc3cef5fbbd02864712260e0e11/Libraries/LibWasm/Rust/build.rs#L21",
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
        index: 14853usize,
        id: "f0955ebed615cbd6",
        pattern: "<CURSOR:\\s*(?<module>(?:[\\S--.]+\\.)*)(?<symbol>[\\S--.]+)>",
        engine: "Rust regex",
        url: "https://github.com/rwightman/wruff/blob/ac3fdaab779edf877906244623697ea7c511c487/crates/ty_completion_eval/src/main.rs#L597",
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
        index: 14806usize,
        id: "6759ea79f19fb0dd",
        pattern: "@RequestMapping\\(\\s*(?:(?:path|value)\\s*=\\s*)?\"([^\"]+)\"\\s*\\)",
        engine: "Rust regex",
        url: "https://github.com/jonathanong/no-mistakes/blob/e691b8cfed84cae682b0713e9299157201cc0557/crates/no-mistakes/src/codebase/lang_frontends/kotlin_http.rs#L59",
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
        index: 14814usize,
        id: "16410995762fad28",
        pattern: "(?s)<script(\\s[^>]*)?>(.*?)</script>",
        engine: "Rust regex",
        url: "https://github.com/runtarahq/runtara/blob/45680867bb7cd636bbd16691222d27aff7d3e082/crates/runtara-server/src/api/handlers/ui.rs#L220",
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
        index: 14719usize,
        id: "b59e2814a0d9a45c",
        pattern: "backtrace( with (\\d+) frames)? \\((\\d+)\\)",
        engine: "Rust regex",
        url: "https://github.com/hashintel/hash/blob/56c4651777a82d1949a2b664b06af3797e41bc4d/libs/error-stack/src/report.rs#L171",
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
        index: 4471usize,
        id: "ddd7c74b67b2bc1e",
        pattern: "<sup class=\"footnote-reference\"( id=\\s*.*?)?><a href=\\s*.*?>\\s*.*?</a></sup>",
        engine: "Rust regex",
        url: "https://github.com/getzola/zola/blob/5835ee8ea605ae7bc6a8dba28f032233a6c00b43/components/markdown/src/markdown.rs#L24",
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
        index: 137usize,
        id: "de1b501a3b4d4b91",
        pattern: " -(V:)?(\\d).(\\d+)-?(arm)?(\\d*)\\s*\\*?\\s*(.*)?",
        engine: "Rust regex",
        url: "https://github.com/PyO3/maturin/blob/479658ad9bce22c6e4955b2e47182111c166e37c/src/python_interpreter/discovery.rs#L178",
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
        index: 14677usize,
        id: "b7d9a48141254258",
        pattern: "<(?:[\\w-]+:)?(?:Main)?ClosedCaption(?:\\s[^>]*)?>([\\s\\S]*?)</(?:[\\w-]+:)?(?:Main)?ClosedCaption>",
        engine: "Rust regex",
        url: "https://github.com/PostPerfection/dcpdoctor/blob/175b71cc99861b9da45b38454734f4316d66a93e/rust/crates/dcpdoctor-core/src/validators.rs#L2249",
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
        index: 14673usize,
        id: "106c44a32b3e295e",
        pattern: "<(?:[\\w-]+:)?MainSound(?:\\s[^>]*)?>([\\s\\S]*?)</(?:[\\w-]+:)?MainSound>",
        engine: "Rust regex",
        url: "https://github.com/PostPerfection/dcpdoctor/blob/175b71cc99861b9da45b38454734f4316d66a93e/rust/crates/dcpdoctor-core/src/validators.rs#L1807",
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
        index: 14662usize,
        id: "28f2052d2156ac32",
        pattern: "<(?:[\\w-]+:)?MainStereoscopicPicture(?:\\s[^>]*)?>([\\s\\S]*?)</(?:[\\w-]+:)?MainStereoscopicPicture>",
        engine: "Rust regex",
        url: "https://github.com/PostPerfection/dcpdoctor/blob/175b71cc99861b9da45b38454734f4316d66a93e/rust/crates/dcpdoctor-core/src/validators.rs#L1090",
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
        index: 14670usize,
        id: "53773f420eeb879a",
        pattern: "<(?:[\\w-]+:)?AuxData(?:\\s[^>]*)?>([\\s\\S]*?)</(?:[\\w-]+:)?AuxData>",
        engine: "Rust regex",
        url: "https://github.com/PostPerfection/dcpdoctor/blob/175b71cc99861b9da45b38454734f4316d66a93e/rust/crates/dcpdoctor-core/src/validators.rs#L1522",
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
        index: 14674usize,
        id: "72005d47d8a976e6",
        pattern: "<(?:[\\w-]+:)?MainSubtitle(?:\\s[^>]*)?>([\\s\\S]*?)</(?:[\\w-]+:)?MainSubtitle>",
        engine: "Rust regex",
        url: "https://github.com/PostPerfection/dcpdoctor/blob/175b71cc99861b9da45b38454734f4316d66a93e/rust/crates/dcpdoctor-core/src/validators.rs#L1844",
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
        index: 14672usize,
        id: "e6872f5185bbbd6a",
        pattern: "<(?:[\\w-]+:)?CompositionMetadataAsset(?:\\s[^>]*)?>([\\s\\S]*?)</(?:[\\w-]+:)?CompositionMetadataAsset>",
        engine: "Rust regex",
        url: "https://github.com/PostPerfection/dcpdoctor/blob/175b71cc99861b9da45b38454734f4316d66a93e/rust/crates/dcpdoctor-core/src/validators.rs#L1720",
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
        index: 14669usize,
        id: "b088215c36191db2",
        pattern: "<(?:[\\w-]+:)?(?:MainSound|MainAudio)(?:\\s[^>]*)?>([\\s\\S]*?)</(?:[\\w-]+:)?(?:MainSound|MainAudio)>",
        engine: "Rust regex",
        url: "https://github.com/PostPerfection/dcpdoctor/blob/175b71cc99861b9da45b38454734f4316d66a93e/rust/crates/dcpdoctor-core/src/validators.rs#L1475",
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
        index: 14666usize,
        id: "11dfa627ee0ac1c2",
        pattern: "<(?:[\\w-]+:)?(?:MainPicture|MainImage|MainStereoscopicPicture)(?:\\s[^>]*)?>([\\s\\S]*?)</(?:[\\w-]+:)?(?:MainPicture|MainImage|MainStereoscopicPicture)>",
        engine: "Rust regex",
        url: "https://github.com/PostPerfection/dcpdoctor/blob/175b71cc99861b9da45b38454734f4316d66a93e/rust/crates/dcpdoctor-core/src/validators.rs#L1326",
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
        index: 14668usize,
        id: "79d4421f8822b442",
        pattern: "<(?:[\\w-]+:)?(?:MainPicture|MainSound|MainSubtitle|MainStereoscopicPicture|(?:Main)?ClosedCaption|MainImage|AuxData)(?:\\s[^>]*)?>([\\s\\S]*?)</(?:[\\w-]+:)?(?:MainPicture|MainSound|MainSubtitle|MainStereoscopicPicture|(?:Main)?ClosedCaption|MainImage|AuxData)>",
        engine: "Rust regex",
        url: "https://github.com/PostPerfection/dcpdoctor/blob/175b71cc99861b9da45b38454734f4316d66a93e/rust/crates/dcpdoctor-core/src/validators.rs#L1386",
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
        index: 4451usize,
        id: "61a87d44e5d850bc",
        pattern: "<script(?:.*type=\"(.*)\")?.*?>",
        engine: "Rust regex",
        url: "https://github.com/XAMPPRocky/tokei/blob/fa44e5194060305576514d59b850353643afbfc8/src/language/embedding.rs#L8",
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
        index: 4474usize,
        id: "99e812430dd780cd",
        pattern: "<template(?:.*lang=\"(.*)\")?.*?>",
        engine: "Rust regex",
        url: "https://github.com/XAMPPRocky/tokei/blob/fa44e5194060305576514d59b850353643afbfc8/src/language/embedding.rs#L16",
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
        index: 4467usize,
        id: "ce9d1cb09e15d8c4",
        pattern: "<style(?:.*lang=\"(.*)\")?.*?>",
        engine: "Rust regex",
        url: "https://github.com/XAMPPRocky/tokei/blob/fa44e5194060305576514d59b850353643afbfc8/src/language/embedding.rs#L12",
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
        index: 14429usize,
        id: "77316227ade4e41b",
        pattern: "\\\\transclude(?:\\[([^\\]]+)\\])?\\{([^}]+)\\}",
        engine: "Rust regex",
        url: "https://github.com/hmarquer/zetteltex/blob/83a0d3fffb99c6a9afff5025e1e8df0deccd204d/crates/zetteltex-cli/src/export.rs#L498",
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
        index: 14560usize,
        id: "8c549235d1a8ab27",
        pattern: "//(?:\\[(?P<revs>[\\w\\-,]+)])?~(?P<adjust>\\?|\\||[v\\^]*)",
        engine: "Rust regex",
        url: "https://github.com/CHERIoT-Platform/cheri-rust/blob/44f162594460964ac94f4abd7ce6e6494b3c3c84/src/tools/compiletest/src/errors.rs#L145",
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
        index: 14852usize,
        id: "45369d4d14ad1797",
        pattern: "https?://openhm\\.xyz/[A-Za-z0-9_-]+(?:\\?[\\w\\d./\\?=%\\-&:+@~!,;]*)?(?:#[\\w\\d./\\?=%\\-&:+@~!,;]*)?",
        engine: "Rust regex",
        url: "https://github.com/hostbill1/ii-openhuman/blob/f9de38d6f9bc252501ef79f772b96aedf3926a4d/src/openhuman/redirect_links/ops.rs#L36",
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
        index: 1094usize,
        id: "86f30db2742701a1",
        pattern: "(?:go\\s)(\\d+(\\.\\d+)+)",
        engine: "Rust regex",
        url: "https://github.com/starship/starship/blob/0b48f454da65c147b360c3d7357d16412d00df4c/src/modules/golang.rs#L104",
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
        index: 14014usize,
        id: "3c3f527748155c51",
        pattern: "<svg\\s([^>\"']|\"[^\"]*\"|'[^']*')*>",
        engine: "Rust regex",
        url: "https://github.com/vercel/next.js/blob/7421a868ad7eb878efcaa27cbc280b39e72ed757/turbopack/crates/turbopack-image/src/process/svg.rs#L29",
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
        index: 14807usize,
        id: "247874b1a2b2653d",
        pattern: "(?s)@(?:(?:Get|Post|Put|Patch|Delete)Mapping|RequestMapping)\\(\\s*(?:(?:path|value)\\s*=\\s*)?\"([^\"]+)\"\\s*\\)(?:\\s*@[A-Za-z_.]+(?:\\([^)]*\\))?)*\\s*(?:(?:public|private|protected|internal|open|override|suspend|inline|tailrec|actual|expect)\\s+)*fun\\s+([A-Za-z_][A-Za-z0-9_]*)\\s*\\(",
        engine: "Rust regex",
        url: "https://github.com/jonathanong/no-mistakes/blob/e691b8cfed84cae682b0713e9299157201cc0557/crates/no-mistakes/src/codebase/lang_frontends/kotlin_http.rs#L67",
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
        index: 14671usize,
        id: "71c0fbc58d1752aa",
        pattern: "<(?:MainPicture|MainStereoscopicPicture|MainImage)(?:\\s[^>]*)?>([\\s\\S]*?)</(?:MainPicture|MainStereoscopicPicture|MainImage)>",
        engine: "Rust regex",
        url: "https://github.com/PostPerfection/dcpdoctor/blob/175b71cc99861b9da45b38454734f4316d66a93e/rust/crates/dcpdoctor-core/src/validators.rs#L1526",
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
    fn setup_native_a9f9bc3e7daaca42(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_A9F9BC3E7DAACA42, GROUP_NAME, "count_rust_w_w_a9f9bc3e7daaca42")]
    #[bench::empty(args = (0usize), setup = setup_native_a9f9bc3e7daaca42)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a9f9bc3e7daaca42)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a9f9bc3e7daaca42)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a9f9bc3e7daaca42)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a9f9bc3e7daaca42)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a9f9bc3e7daaca42)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a9f9bc3e7daaca42)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a9f9bc3e7daaca42)]
    #[bench::space_run(args = (8usize), setup = setup_native_a9f9bc3e7daaca42)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a9f9bc3e7daaca42)]
    #[bench::alternating(args = (10usize), setup = setup_native_a9f9bc3e7daaca42)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a9f9bc3e7daaca42)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a9f9bc3e7daaca42)]
    fn native_a9f9bc3e7daaca42(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a9f9bc3e7daaca42"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a9f9bc3e7daaca42(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A9F9BC3E7DAACA42,
        GROUP_NAME,
        "count_rust_w_w_a9f9bc3e7daaca42"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a9f9bc3e7daaca42)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a9f9bc3e7daaca42)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a9f9bc3e7daaca42)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a9f9bc3e7daaca42)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a9f9bc3e7daaca42)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a9f9bc3e7daaca42)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a9f9bc3e7daaca42)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a9f9bc3e7daaca42)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a9f9bc3e7daaca42)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a9f9bc3e7daaca42)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a9f9bc3e7daaca42)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a9f9bc3e7daaca42)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a9f9bc3e7daaca42)]
    fn reference_a9f9bc3e7daaca42(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a9f9bc3e7daaca42"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fc58739fd7f0c7ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FC58739FD7F0C7AE,
        GROUP_NAME,
        "count_rust_at_s_d_1_fc58739fd7f0c7ae"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fc58739fd7f0c7ae)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fc58739fd7f0c7ae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fc58739fd7f0c7ae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fc58739fd7f0c7ae)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fc58739fd7f0c7ae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fc58739fd7f0c7ae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fc58739fd7f0c7ae)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fc58739fd7f0c7ae)]
    #[bench::space_run(args = (8usize), setup = setup_native_fc58739fd7f0c7ae)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fc58739fd7f0c7ae)]
    #[bench::alternating(args = (10usize), setup = setup_native_fc58739fd7f0c7ae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fc58739fd7f0c7ae)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fc58739fd7f0c7ae)]
    fn native_fc58739fd7f0c7ae(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fc58739fd7f0c7ae"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fc58739fd7f0c7ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FC58739FD7F0C7AE,
        GROUP_NAME,
        "count_rust_at_s_d_1_fc58739fd7f0c7ae"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fc58739fd7f0c7ae)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fc58739fd7f0c7ae)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fc58739fd7f0c7ae)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fc58739fd7f0c7ae)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fc58739fd7f0c7ae)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fc58739fd7f0c7ae)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fc58739fd7f0c7ae)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fc58739fd7f0c7ae)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fc58739fd7f0c7ae)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fc58739fd7f0c7ae)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fc58739fd7f0c7ae)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fc58739fd7f0c7ae)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fc58739fd7f0c7ae)]
    fn reference_fc58739fd7f0c7ae(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fc58739fd7f0c7ae"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a1729d520dcd69f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A1729D520DCD69F5,
        GROUP_NAME,
        "count_rust_ssh_s_w_s_a1729d520dcd69f5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a1729d520dcd69f5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a1729d520dcd69f5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a1729d520dcd69f5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a1729d520dcd69f5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a1729d520dcd69f5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a1729d520dcd69f5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a1729d520dcd69f5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a1729d520dcd69f5)]
    #[bench::space_run(args = (8usize), setup = setup_native_a1729d520dcd69f5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a1729d520dcd69f5)]
    #[bench::alternating(args = (10usize), setup = setup_native_a1729d520dcd69f5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a1729d520dcd69f5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a1729d520dcd69f5)]
    fn native_a1729d520dcd69f5(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a1729d520dcd69f5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a1729d520dcd69f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A1729D520DCD69F5,
        GROUP_NAME,
        "count_rust_ssh_s_w_s_a1729d520dcd69f5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a1729d520dcd69f5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a1729d520dcd69f5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a1729d520dcd69f5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a1729d520dcd69f5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a1729d520dcd69f5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a1729d520dcd69f5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a1729d520dcd69f5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a1729d520dcd69f5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a1729d520dcd69f5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a1729d520dcd69f5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a1729d520dcd69f5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a1729d520dcd69f5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a1729d520dcd69f5)]
    fn reference_a1729d520dcd69f5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a1729d520dcd69f5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_46e40f9f19f82271(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_46E40F9F19F82271,
        GROUP_NAME,
        "count_rust_every_s_day_s_46e40f9f19f82271"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_46e40f9f19f82271)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_46e40f9f19f82271)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_46e40f9f19f82271)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_46e40f9f19f82271)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_46e40f9f19f82271)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_46e40f9f19f82271)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_46e40f9f19f82271)]
    #[bench::zero_run(args = (7usize), setup = setup_native_46e40f9f19f82271)]
    #[bench::space_run(args = (8usize), setup = setup_native_46e40f9f19f82271)]
    #[bench::newline_run(args = (9usize), setup = setup_native_46e40f9f19f82271)]
    #[bench::alternating(args = (10usize), setup = setup_native_46e40f9f19f82271)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_46e40f9f19f82271)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_46e40f9f19f82271)]
    fn native_46e40f9f19f82271(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_46e40f9f19f82271"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_46e40f9f19f82271(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_46E40F9F19F82271,
        GROUP_NAME,
        "count_rust_every_s_day_s_46e40f9f19f82271"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_46e40f9f19f82271)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_46e40f9f19f82271)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_46e40f9f19f82271)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_46e40f9f19f82271)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_46e40f9f19f82271)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_46e40f9f19f82271)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_46e40f9f19f82271)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_46e40f9f19f82271)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_46e40f9f19f82271)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_46e40f9f19f82271)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_46e40f9f19f82271)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_46e40f9f19f82271)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_46e40f9f19f82271)]
    fn reference_46e40f9f19f82271(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_46e40f9f19f82271"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9d6aa4cea25ea298(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9D6AA4CEA25EA298,
        GROUP_NAME,
        "count_rust_docker_s_push_login_9d6aa4cea25ea298"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9d6aa4cea25ea298)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9d6aa4cea25ea298)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9d6aa4cea25ea298)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9d6aa4cea25ea298)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9d6aa4cea25ea298)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9d6aa4cea25ea298)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9d6aa4cea25ea298)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9d6aa4cea25ea298)]
    #[bench::space_run(args = (8usize), setup = setup_native_9d6aa4cea25ea298)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9d6aa4cea25ea298)]
    #[bench::alternating(args = (10usize), setup = setup_native_9d6aa4cea25ea298)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9d6aa4cea25ea298)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9d6aa4cea25ea298)]
    fn native_9d6aa4cea25ea298(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9d6aa4cea25ea298"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9d6aa4cea25ea298(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9D6AA4CEA25EA298,
        GROUP_NAME,
        "count_rust_docker_s_push_login_9d6aa4cea25ea298"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9d6aa4cea25ea298)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9d6aa4cea25ea298)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9d6aa4cea25ea298)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9d6aa4cea25ea298)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9d6aa4cea25ea298)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9d6aa4cea25ea298)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9d6aa4cea25ea298)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9d6aa4cea25ea298)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9d6aa4cea25ea298)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9d6aa4cea25ea298)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9d6aa4cea25ea298)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9d6aa4cea25ea298)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9d6aa4cea25ea298)]
    fn reference_9d6aa4cea25ea298(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9d6aa4cea25ea298"
        );
        std::hint::black_box(result)
    }
    fn setup_native_24b2f5685d712dd1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_24B2F5685D712DD1,
        GROUP_NAME,
        "count_rust_n_r_n_r_24b2f5685d712dd1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_24b2f5685d712dd1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_24b2f5685d712dd1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_24b2f5685d712dd1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_24b2f5685d712dd1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_24b2f5685d712dd1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_24b2f5685d712dd1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_24b2f5685d712dd1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_24b2f5685d712dd1)]
    #[bench::space_run(args = (8usize), setup = setup_native_24b2f5685d712dd1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_24b2f5685d712dd1)]
    #[bench::alternating(args = (10usize), setup = setup_native_24b2f5685d712dd1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_24b2f5685d712dd1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_24b2f5685d712dd1)]
    fn native_24b2f5685d712dd1(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_24b2f5685d712dd1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_24b2f5685d712dd1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_24B2F5685D712DD1,
        GROUP_NAME,
        "count_rust_n_r_n_r_24b2f5685d712dd1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_24b2f5685d712dd1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_24b2f5685d712dd1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_24b2f5685d712dd1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_24b2f5685d712dd1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_24b2f5685d712dd1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_24b2f5685d712dd1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_24b2f5685d712dd1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_24b2f5685d712dd1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_24b2f5685d712dd1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_24b2f5685d712dd1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_24b2f5685d712dd1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_24b2f5685d712dd1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_24b2f5685d712dd1)]
    fn reference_24b2f5685d712dd1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_24b2f5685d712dd1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_42e94e2d1a4cecdd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_42E94E2D1A4CECDD,
        GROUP_NAME,
        "count_rust_m_s_w_s_42e94e2d1a4cecdd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_42e94e2d1a4cecdd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_42e94e2d1a4cecdd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_42e94e2d1a4cecdd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_42e94e2d1a4cecdd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_42e94e2d1a4cecdd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_42e94e2d1a4cecdd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_42e94e2d1a4cecdd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_42e94e2d1a4cecdd)]
    #[bench::space_run(args = (8usize), setup = setup_native_42e94e2d1a4cecdd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_42e94e2d1a4cecdd)]
    #[bench::alternating(args = (10usize), setup = setup_native_42e94e2d1a4cecdd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_42e94e2d1a4cecdd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_42e94e2d1a4cecdd)]
    fn native_42e94e2d1a4cecdd(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_42e94e2d1a4cecdd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_42e94e2d1a4cecdd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_42E94E2D1A4CECDD,
        GROUP_NAME,
        "count_rust_m_s_w_s_42e94e2d1a4cecdd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_42e94e2d1a4cecdd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_42e94e2d1a4cecdd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_42e94e2d1a4cecdd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_42e94e2d1a4cecdd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_42e94e2d1a4cecdd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_42e94e2d1a4cecdd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_42e94e2d1a4cecdd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_42e94e2d1a4cecdd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_42e94e2d1a4cecdd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_42e94e2d1a4cecdd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_42e94e2d1a4cecdd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_42e94e2d1a4cecdd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_42e94e2d1a4cecdd)]
    fn reference_42e94e2d1a4cecdd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_42e94e2d1a4cecdd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f0955ebed615cbd6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F0955EBED615CBD6,
        GROUP_NAME,
        "count_rust_cursor_s_module_s_f0955ebed615cbd6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f0955ebed615cbd6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f0955ebed615cbd6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f0955ebed615cbd6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f0955ebed615cbd6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f0955ebed615cbd6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f0955ebed615cbd6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f0955ebed615cbd6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f0955ebed615cbd6)]
    #[bench::space_run(args = (8usize), setup = setup_native_f0955ebed615cbd6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f0955ebed615cbd6)]
    #[bench::alternating(args = (10usize), setup = setup_native_f0955ebed615cbd6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f0955ebed615cbd6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f0955ebed615cbd6)]
    fn native_f0955ebed615cbd6(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f0955ebed615cbd6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f0955ebed615cbd6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F0955EBED615CBD6,
        GROUP_NAME,
        "count_rust_cursor_s_module_s_f0955ebed615cbd6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f0955ebed615cbd6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f0955ebed615cbd6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f0955ebed615cbd6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f0955ebed615cbd6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f0955ebed615cbd6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f0955ebed615cbd6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f0955ebed615cbd6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f0955ebed615cbd6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f0955ebed615cbd6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f0955ebed615cbd6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f0955ebed615cbd6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f0955ebed615cbd6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f0955ebed615cbd6)]
    fn reference_f0955ebed615cbd6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f0955ebed615cbd6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6759ea79f19fb0dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6759EA79F19FB0DD,
        GROUP_NAME,
        "count_rust_requestmapping_s_path_value_6759ea79f19fb0dd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6759ea79f19fb0dd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6759ea79f19fb0dd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6759ea79f19fb0dd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6759ea79f19fb0dd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6759ea79f19fb0dd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6759ea79f19fb0dd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6759ea79f19fb0dd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6759ea79f19fb0dd)]
    #[bench::space_run(args = (8usize), setup = setup_native_6759ea79f19fb0dd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6759ea79f19fb0dd)]
    #[bench::alternating(args = (10usize), setup = setup_native_6759ea79f19fb0dd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6759ea79f19fb0dd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6759ea79f19fb0dd)]
    fn native_6759ea79f19fb0dd(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6759ea79f19fb0dd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6759ea79f19fb0dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6759EA79F19FB0DD,
        GROUP_NAME,
        "count_rust_requestmapping_s_path_value_6759ea79f19fb0dd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6759ea79f19fb0dd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6759ea79f19fb0dd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6759ea79f19fb0dd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6759ea79f19fb0dd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6759ea79f19fb0dd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6759ea79f19fb0dd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6759ea79f19fb0dd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6759ea79f19fb0dd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6759ea79f19fb0dd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6759ea79f19fb0dd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6759ea79f19fb0dd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6759ea79f19fb0dd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6759ea79f19fb0dd)]
    fn reference_6759ea79f19fb0dd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6759ea79f19fb0dd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_16410995762fad28(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_16410995762FAD28,
        GROUP_NAME,
        "count_rust_s_script_s_script_16410995762fad28"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_16410995762fad28)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_16410995762fad28)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_16410995762fad28)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_16410995762fad28)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_16410995762fad28)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_16410995762fad28)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_16410995762fad28)]
    #[bench::zero_run(args = (7usize), setup = setup_native_16410995762fad28)]
    #[bench::space_run(args = (8usize), setup = setup_native_16410995762fad28)]
    #[bench::newline_run(args = (9usize), setup = setup_native_16410995762fad28)]
    #[bench::alternating(args = (10usize), setup = setup_native_16410995762fad28)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_16410995762fad28)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_16410995762fad28)]
    fn native_16410995762fad28(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_16410995762fad28"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_16410995762fad28(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_16410995762FAD28,
        GROUP_NAME,
        "count_rust_s_script_s_script_16410995762fad28"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_16410995762fad28)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_16410995762fad28)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_16410995762fad28)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_16410995762fad28)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_16410995762fad28)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_16410995762fad28)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_16410995762fad28)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_16410995762fad28)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_16410995762fad28)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_16410995762fad28)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_16410995762fad28)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_16410995762fad28)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_16410995762fad28)]
    fn reference_16410995762fad28(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_16410995762fad28"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b59e2814a0d9a45c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B59E2814A0D9A45C,
        GROUP_NAME,
        "count_rust_backtrace_with_d_frames_b59e2814a0d9a45c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b59e2814a0d9a45c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b59e2814a0d9a45c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b59e2814a0d9a45c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b59e2814a0d9a45c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b59e2814a0d9a45c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b59e2814a0d9a45c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b59e2814a0d9a45c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b59e2814a0d9a45c)]
    #[bench::space_run(args = (8usize), setup = setup_native_b59e2814a0d9a45c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b59e2814a0d9a45c)]
    #[bench::alternating(args = (10usize), setup = setup_native_b59e2814a0d9a45c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b59e2814a0d9a45c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b59e2814a0d9a45c)]
    fn native_b59e2814a0d9a45c(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b59e2814a0d9a45c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b59e2814a0d9a45c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B59E2814A0D9A45C,
        GROUP_NAME,
        "count_rust_backtrace_with_d_frames_b59e2814a0d9a45c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b59e2814a0d9a45c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b59e2814a0d9a45c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b59e2814a0d9a45c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b59e2814a0d9a45c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b59e2814a0d9a45c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b59e2814a0d9a45c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b59e2814a0d9a45c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b59e2814a0d9a45c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b59e2814a0d9a45c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b59e2814a0d9a45c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b59e2814a0d9a45c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b59e2814a0d9a45c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b59e2814a0d9a45c)]
    fn reference_b59e2814a0d9a45c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b59e2814a0d9a45c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ddd7c74b67b2bc1e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DDD7C74B67B2BC1E,
        GROUP_NAME,
        "count_rust_sup_class_footnote_reference_ddd7c74b67b2bc1e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ddd7c74b67b2bc1e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ddd7c74b67b2bc1e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ddd7c74b67b2bc1e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ddd7c74b67b2bc1e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ddd7c74b67b2bc1e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ddd7c74b67b2bc1e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ddd7c74b67b2bc1e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ddd7c74b67b2bc1e)]
    #[bench::space_run(args = (8usize), setup = setup_native_ddd7c74b67b2bc1e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ddd7c74b67b2bc1e)]
    #[bench::alternating(args = (10usize), setup = setup_native_ddd7c74b67b2bc1e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ddd7c74b67b2bc1e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ddd7c74b67b2bc1e)]
    fn native_ddd7c74b67b2bc1e(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ddd7c74b67b2bc1e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ddd7c74b67b2bc1e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DDD7C74B67B2BC1E,
        GROUP_NAME,
        "count_rust_sup_class_footnote_reference_ddd7c74b67b2bc1e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ddd7c74b67b2bc1e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ddd7c74b67b2bc1e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ddd7c74b67b2bc1e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ddd7c74b67b2bc1e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ddd7c74b67b2bc1e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ddd7c74b67b2bc1e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ddd7c74b67b2bc1e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ddd7c74b67b2bc1e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ddd7c74b67b2bc1e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ddd7c74b67b2bc1e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ddd7c74b67b2bc1e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ddd7c74b67b2bc1e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ddd7c74b67b2bc1e)]
    fn reference_ddd7c74b67b2bc1e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ddd7c74b67b2bc1e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_de1b501a3b4d4b91(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DE1B501A3B4D4B91,
        GROUP_NAME,
        "count_rust_v_d_d_arm_de1b501a3b4d4b91"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_de1b501a3b4d4b91)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_de1b501a3b4d4b91)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_de1b501a3b4d4b91)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_de1b501a3b4d4b91)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_de1b501a3b4d4b91)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_de1b501a3b4d4b91)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_de1b501a3b4d4b91)]
    #[bench::zero_run(args = (7usize), setup = setup_native_de1b501a3b4d4b91)]
    #[bench::space_run(args = (8usize), setup = setup_native_de1b501a3b4d4b91)]
    #[bench::newline_run(args = (9usize), setup = setup_native_de1b501a3b4d4b91)]
    #[bench::alternating(args = (10usize), setup = setup_native_de1b501a3b4d4b91)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_de1b501a3b4d4b91)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_de1b501a3b4d4b91)]
    fn native_de1b501a3b4d4b91(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_de1b501a3b4d4b91"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_de1b501a3b4d4b91(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DE1B501A3B4D4B91,
        GROUP_NAME,
        "count_rust_v_d_d_arm_de1b501a3b4d4b91"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_de1b501a3b4d4b91)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_de1b501a3b4d4b91)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_de1b501a3b4d4b91)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_de1b501a3b4d4b91)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_de1b501a3b4d4b91)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_de1b501a3b4d4b91)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_de1b501a3b4d4b91)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_de1b501a3b4d4b91)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_de1b501a3b4d4b91)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_de1b501a3b4d4b91)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_de1b501a3b4d4b91)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_de1b501a3b4d4b91)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_de1b501a3b4d4b91)]
    fn reference_de1b501a3b4d4b91(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_de1b501a3b4d4b91"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b7d9a48141254258(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B7D9A48141254258,
        GROUP_NAME,
        "count_rust_w_main_closedcaption_s_b7d9a48141254258"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b7d9a48141254258)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b7d9a48141254258)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b7d9a48141254258)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b7d9a48141254258)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b7d9a48141254258)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b7d9a48141254258)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b7d9a48141254258)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b7d9a48141254258)]
    #[bench::space_run(args = (8usize), setup = setup_native_b7d9a48141254258)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b7d9a48141254258)]
    #[bench::alternating(args = (10usize), setup = setup_native_b7d9a48141254258)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b7d9a48141254258)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b7d9a48141254258)]
    fn native_b7d9a48141254258(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b7d9a48141254258"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b7d9a48141254258(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B7D9A48141254258,
        GROUP_NAME,
        "count_rust_w_main_closedcaption_s_b7d9a48141254258"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b7d9a48141254258)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b7d9a48141254258)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b7d9a48141254258)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b7d9a48141254258)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b7d9a48141254258)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b7d9a48141254258)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b7d9a48141254258)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b7d9a48141254258)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b7d9a48141254258)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b7d9a48141254258)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b7d9a48141254258)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b7d9a48141254258)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b7d9a48141254258)]
    fn reference_b7d9a48141254258(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b7d9a48141254258"
        );
        std::hint::black_box(result)
    }
    fn setup_native_106c44a32b3e295e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_106C44A32B3E295E,
        GROUP_NAME,
        "count_rust_w_mainsound_s_s_106c44a32b3e295e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_106c44a32b3e295e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_106c44a32b3e295e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_106c44a32b3e295e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_106c44a32b3e295e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_106c44a32b3e295e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_106c44a32b3e295e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_106c44a32b3e295e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_106c44a32b3e295e)]
    #[bench::space_run(args = (8usize), setup = setup_native_106c44a32b3e295e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_106c44a32b3e295e)]
    #[bench::alternating(args = (10usize), setup = setup_native_106c44a32b3e295e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_106c44a32b3e295e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_106c44a32b3e295e)]
    fn native_106c44a32b3e295e(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_106c44a32b3e295e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_106c44a32b3e295e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_106C44A32B3E295E,
        GROUP_NAME,
        "count_rust_w_mainsound_s_s_106c44a32b3e295e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_106c44a32b3e295e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_106c44a32b3e295e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_106c44a32b3e295e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_106c44a32b3e295e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_106c44a32b3e295e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_106c44a32b3e295e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_106c44a32b3e295e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_106c44a32b3e295e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_106c44a32b3e295e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_106c44a32b3e295e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_106c44a32b3e295e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_106c44a32b3e295e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_106c44a32b3e295e)]
    fn reference_106c44a32b3e295e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_106c44a32b3e295e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_28f2052d2156ac32(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_28F2052D2156AC32,
        GROUP_NAME,
        "count_rust_w_mainstereoscopicpicture_s_28f2052d2156ac32"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_28f2052d2156ac32)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_28f2052d2156ac32)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_28f2052d2156ac32)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_28f2052d2156ac32)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_28f2052d2156ac32)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_28f2052d2156ac32)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_28f2052d2156ac32)]
    #[bench::zero_run(args = (7usize), setup = setup_native_28f2052d2156ac32)]
    #[bench::space_run(args = (8usize), setup = setup_native_28f2052d2156ac32)]
    #[bench::newline_run(args = (9usize), setup = setup_native_28f2052d2156ac32)]
    #[bench::alternating(args = (10usize), setup = setup_native_28f2052d2156ac32)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_28f2052d2156ac32)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_28f2052d2156ac32)]
    fn native_28f2052d2156ac32(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_28f2052d2156ac32"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_28f2052d2156ac32(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_28F2052D2156AC32,
        GROUP_NAME,
        "count_rust_w_mainstereoscopicpicture_s_28f2052d2156ac32"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_28f2052d2156ac32)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_28f2052d2156ac32)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_28f2052d2156ac32)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_28f2052d2156ac32)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_28f2052d2156ac32)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_28f2052d2156ac32)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_28f2052d2156ac32)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_28f2052d2156ac32)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_28f2052d2156ac32)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_28f2052d2156ac32)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_28f2052d2156ac32)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_28f2052d2156ac32)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_28f2052d2156ac32)]
    fn reference_28f2052d2156ac32(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_28f2052d2156ac32"
        );
        std::hint::black_box(result)
    }
    fn setup_native_53773f420eeb879a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_53773F420EEB879A,
        GROUP_NAME,
        "count_rust_w_auxdata_s_s_53773f420eeb879a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_53773f420eeb879a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_53773f420eeb879a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_53773f420eeb879a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_53773f420eeb879a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_53773f420eeb879a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_53773f420eeb879a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_53773f420eeb879a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_53773f420eeb879a)]
    #[bench::space_run(args = (8usize), setup = setup_native_53773f420eeb879a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_53773f420eeb879a)]
    #[bench::alternating(args = (10usize), setup = setup_native_53773f420eeb879a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_53773f420eeb879a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_53773f420eeb879a)]
    fn native_53773f420eeb879a(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_53773f420eeb879a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_53773f420eeb879a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_53773F420EEB879A,
        GROUP_NAME,
        "count_rust_w_auxdata_s_s_53773f420eeb879a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_53773f420eeb879a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_53773f420eeb879a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_53773f420eeb879a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_53773f420eeb879a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_53773f420eeb879a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_53773f420eeb879a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_53773f420eeb879a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_53773f420eeb879a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_53773f420eeb879a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_53773f420eeb879a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_53773f420eeb879a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_53773f420eeb879a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_53773f420eeb879a)]
    fn reference_53773f420eeb879a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_53773f420eeb879a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_72005d47d8a976e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_72005D47D8A976E6,
        GROUP_NAME,
        "count_rust_w_mainsubtitle_s_s_72005d47d8a976e6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_72005d47d8a976e6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_72005d47d8a976e6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_72005d47d8a976e6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_72005d47d8a976e6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_72005d47d8a976e6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_72005d47d8a976e6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_72005d47d8a976e6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_72005d47d8a976e6)]
    #[bench::space_run(args = (8usize), setup = setup_native_72005d47d8a976e6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_72005d47d8a976e6)]
    #[bench::alternating(args = (10usize), setup = setup_native_72005d47d8a976e6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_72005d47d8a976e6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_72005d47d8a976e6)]
    fn native_72005d47d8a976e6(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_72005d47d8a976e6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_72005d47d8a976e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_72005D47D8A976E6,
        GROUP_NAME,
        "count_rust_w_mainsubtitle_s_s_72005d47d8a976e6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_72005d47d8a976e6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_72005d47d8a976e6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_72005d47d8a976e6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_72005d47d8a976e6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_72005d47d8a976e6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_72005d47d8a976e6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_72005d47d8a976e6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_72005d47d8a976e6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_72005d47d8a976e6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_72005d47d8a976e6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_72005d47d8a976e6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_72005d47d8a976e6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_72005d47d8a976e6)]
    fn reference_72005d47d8a976e6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_72005d47d8a976e6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e6872f5185bbbd6a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E6872F5185BBBD6A,
        GROUP_NAME,
        "count_rust_w_compositionmetadataasset_s_e6872f5185bbbd6a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e6872f5185bbbd6a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e6872f5185bbbd6a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e6872f5185bbbd6a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e6872f5185bbbd6a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e6872f5185bbbd6a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e6872f5185bbbd6a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e6872f5185bbbd6a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e6872f5185bbbd6a)]
    #[bench::space_run(args = (8usize), setup = setup_native_e6872f5185bbbd6a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e6872f5185bbbd6a)]
    #[bench::alternating(args = (10usize), setup = setup_native_e6872f5185bbbd6a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e6872f5185bbbd6a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e6872f5185bbbd6a)]
    fn native_e6872f5185bbbd6a(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e6872f5185bbbd6a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e6872f5185bbbd6a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E6872F5185BBBD6A,
        GROUP_NAME,
        "count_rust_w_compositionmetadataasset_s_e6872f5185bbbd6a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e6872f5185bbbd6a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e6872f5185bbbd6a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e6872f5185bbbd6a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e6872f5185bbbd6a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e6872f5185bbbd6a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e6872f5185bbbd6a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e6872f5185bbbd6a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e6872f5185bbbd6a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e6872f5185bbbd6a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e6872f5185bbbd6a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e6872f5185bbbd6a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e6872f5185bbbd6a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e6872f5185bbbd6a)]
    fn reference_e6872f5185bbbd6a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e6872f5185bbbd6a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b088215c36191db2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B088215C36191DB2,
        GROUP_NAME,
        "count_rust_w_mainsound_mainaudio_s_b088215c36191db2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b088215c36191db2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b088215c36191db2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b088215c36191db2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b088215c36191db2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b088215c36191db2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b088215c36191db2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b088215c36191db2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b088215c36191db2)]
    #[bench::space_run(args = (8usize), setup = setup_native_b088215c36191db2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b088215c36191db2)]
    #[bench::alternating(args = (10usize), setup = setup_native_b088215c36191db2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b088215c36191db2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b088215c36191db2)]
    fn native_b088215c36191db2(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b088215c36191db2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b088215c36191db2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B088215C36191DB2,
        GROUP_NAME,
        "count_rust_w_mainsound_mainaudio_s_b088215c36191db2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b088215c36191db2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b088215c36191db2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b088215c36191db2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b088215c36191db2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b088215c36191db2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b088215c36191db2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b088215c36191db2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b088215c36191db2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b088215c36191db2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b088215c36191db2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b088215c36191db2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b088215c36191db2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b088215c36191db2)]
    fn reference_b088215c36191db2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b088215c36191db2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_11dfa627ee0ac1c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_11DFA627EE0AC1C2,
        GROUP_NAME,
        "count_rust_w_mainpicture_mainimage_main_11dfa627ee0ac1c2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_11dfa627ee0ac1c2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_11dfa627ee0ac1c2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_11dfa627ee0ac1c2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_11dfa627ee0ac1c2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_11dfa627ee0ac1c2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_11dfa627ee0ac1c2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_11dfa627ee0ac1c2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_11dfa627ee0ac1c2)]
    #[bench::space_run(args = (8usize), setup = setup_native_11dfa627ee0ac1c2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_11dfa627ee0ac1c2)]
    #[bench::alternating(args = (10usize), setup = setup_native_11dfa627ee0ac1c2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_11dfa627ee0ac1c2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_11dfa627ee0ac1c2)]
    fn native_11dfa627ee0ac1c2(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_11dfa627ee0ac1c2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_11dfa627ee0ac1c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_11DFA627EE0AC1C2,
        GROUP_NAME,
        "count_rust_w_mainpicture_mainimage_main_11dfa627ee0ac1c2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_11dfa627ee0ac1c2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_11dfa627ee0ac1c2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_11dfa627ee0ac1c2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_11dfa627ee0ac1c2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_11dfa627ee0ac1c2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_11dfa627ee0ac1c2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_11dfa627ee0ac1c2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_11dfa627ee0ac1c2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_11dfa627ee0ac1c2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_11dfa627ee0ac1c2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_11dfa627ee0ac1c2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_11dfa627ee0ac1c2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_11dfa627ee0ac1c2)]
    fn reference_11dfa627ee0ac1c2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_11dfa627ee0ac1c2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_79d4421f8822b442(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_79D4421F8822B442,
        GROUP_NAME,
        "count_rust_w_mainpicture_mainsound_main_79d4421f8822b442"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_79d4421f8822b442)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_79d4421f8822b442)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_79d4421f8822b442)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_79d4421f8822b442)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_79d4421f8822b442)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_79d4421f8822b442)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_79d4421f8822b442)]
    #[bench::zero_run(args = (7usize), setup = setup_native_79d4421f8822b442)]
    #[bench::space_run(args = (8usize), setup = setup_native_79d4421f8822b442)]
    #[bench::newline_run(args = (9usize), setup = setup_native_79d4421f8822b442)]
    #[bench::alternating(args = (10usize), setup = setup_native_79d4421f8822b442)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_79d4421f8822b442)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_79d4421f8822b442)]
    fn native_79d4421f8822b442(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_79d4421f8822b442"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_79d4421f8822b442(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_79D4421F8822B442,
        GROUP_NAME,
        "count_rust_w_mainpicture_mainsound_main_79d4421f8822b442"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_79d4421f8822b442)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_79d4421f8822b442)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_79d4421f8822b442)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_79d4421f8822b442)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_79d4421f8822b442)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_79d4421f8822b442)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_79d4421f8822b442)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_79d4421f8822b442)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_79d4421f8822b442)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_79d4421f8822b442)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_79d4421f8822b442)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_79d4421f8822b442)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_79d4421f8822b442)]
    fn reference_79d4421f8822b442(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_79d4421f8822b442"
        );
        std::hint::black_box(result)
    }
    fn setup_native_61a87d44e5d850bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_61A87D44E5D850BC,
        GROUP_NAME,
        "count_rust_script_type_61a87d44e5d850bc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_61a87d44e5d850bc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_61a87d44e5d850bc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_61a87d44e5d850bc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_61a87d44e5d850bc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_61a87d44e5d850bc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_61a87d44e5d850bc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_61a87d44e5d850bc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_61a87d44e5d850bc)]
    #[bench::space_run(args = (8usize), setup = setup_native_61a87d44e5d850bc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_61a87d44e5d850bc)]
    #[bench::alternating(args = (10usize), setup = setup_native_61a87d44e5d850bc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_61a87d44e5d850bc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_61a87d44e5d850bc)]
    fn native_61a87d44e5d850bc(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_61a87d44e5d850bc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_61a87d44e5d850bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_61A87D44E5D850BC,
        GROUP_NAME,
        "count_rust_script_type_61a87d44e5d850bc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_61a87d44e5d850bc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_61a87d44e5d850bc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_61a87d44e5d850bc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_61a87d44e5d850bc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_61a87d44e5d850bc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_61a87d44e5d850bc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_61a87d44e5d850bc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_61a87d44e5d850bc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_61a87d44e5d850bc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_61a87d44e5d850bc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_61a87d44e5d850bc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_61a87d44e5d850bc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_61a87d44e5d850bc)]
    fn reference_61a87d44e5d850bc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_61a87d44e5d850bc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_99e812430dd780cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_99E812430DD780CD,
        GROUP_NAME,
        "count_rust_template_lang_99e812430dd780cd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_99e812430dd780cd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_99e812430dd780cd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_99e812430dd780cd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_99e812430dd780cd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_99e812430dd780cd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_99e812430dd780cd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_99e812430dd780cd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_99e812430dd780cd)]
    #[bench::space_run(args = (8usize), setup = setup_native_99e812430dd780cd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_99e812430dd780cd)]
    #[bench::alternating(args = (10usize), setup = setup_native_99e812430dd780cd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_99e812430dd780cd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_99e812430dd780cd)]
    fn native_99e812430dd780cd(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_99e812430dd780cd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_99e812430dd780cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_99E812430DD780CD,
        GROUP_NAME,
        "count_rust_template_lang_99e812430dd780cd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_99e812430dd780cd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_99e812430dd780cd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_99e812430dd780cd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_99e812430dd780cd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_99e812430dd780cd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_99e812430dd780cd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_99e812430dd780cd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_99e812430dd780cd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_99e812430dd780cd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_99e812430dd780cd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_99e812430dd780cd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_99e812430dd780cd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_99e812430dd780cd)]
    fn reference_99e812430dd780cd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_99e812430dd780cd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ce9d1cb09e15d8c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CE9D1CB09E15D8C4,
        GROUP_NAME,
        "count_rust_style_lang_ce9d1cb09e15d8c4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ce9d1cb09e15d8c4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ce9d1cb09e15d8c4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ce9d1cb09e15d8c4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ce9d1cb09e15d8c4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ce9d1cb09e15d8c4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ce9d1cb09e15d8c4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ce9d1cb09e15d8c4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ce9d1cb09e15d8c4)]
    #[bench::space_run(args = (8usize), setup = setup_native_ce9d1cb09e15d8c4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ce9d1cb09e15d8c4)]
    #[bench::alternating(args = (10usize), setup = setup_native_ce9d1cb09e15d8c4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ce9d1cb09e15d8c4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ce9d1cb09e15d8c4)]
    fn native_ce9d1cb09e15d8c4(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ce9d1cb09e15d8c4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ce9d1cb09e15d8c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CE9D1CB09E15D8C4,
        GROUP_NAME,
        "count_rust_style_lang_ce9d1cb09e15d8c4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ce9d1cb09e15d8c4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ce9d1cb09e15d8c4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ce9d1cb09e15d8c4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ce9d1cb09e15d8c4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ce9d1cb09e15d8c4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ce9d1cb09e15d8c4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ce9d1cb09e15d8c4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ce9d1cb09e15d8c4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ce9d1cb09e15d8c4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ce9d1cb09e15d8c4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ce9d1cb09e15d8c4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ce9d1cb09e15d8c4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ce9d1cb09e15d8c4)]
    fn reference_ce9d1cb09e15d8c4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ce9d1cb09e15d8c4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_77316227ade4e41b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_77316227ADE4E41B,
        GROUP_NAME,
        "count_rust_transclude_77316227ade4e41b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_77316227ade4e41b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_77316227ade4e41b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_77316227ade4e41b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_77316227ade4e41b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_77316227ade4e41b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_77316227ade4e41b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_77316227ade4e41b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_77316227ade4e41b)]
    #[bench::space_run(args = (8usize), setup = setup_native_77316227ade4e41b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_77316227ade4e41b)]
    #[bench::alternating(args = (10usize), setup = setup_native_77316227ade4e41b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_77316227ade4e41b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_77316227ade4e41b)]
    fn native_77316227ade4e41b(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_77316227ade4e41b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_77316227ade4e41b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_77316227ADE4E41B,
        GROUP_NAME,
        "count_rust_transclude_77316227ade4e41b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_77316227ade4e41b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_77316227ade4e41b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_77316227ade4e41b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_77316227ade4e41b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_77316227ade4e41b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_77316227ade4e41b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_77316227ade4e41b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_77316227ade4e41b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_77316227ade4e41b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_77316227ade4e41b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_77316227ade4e41b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_77316227ade4e41b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_77316227ade4e41b)]
    fn reference_77316227ade4e41b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_77316227ade4e41b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8c549235d1a8ab27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8C549235D1A8AB27,
        GROUP_NAME,
        "count_rust_p_revs_w_p_8c549235d1a8ab27"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8c549235d1a8ab27)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8c549235d1a8ab27)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8c549235d1a8ab27)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8c549235d1a8ab27)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8c549235d1a8ab27)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8c549235d1a8ab27)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8c549235d1a8ab27)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8c549235d1a8ab27)]
    #[bench::space_run(args = (8usize), setup = setup_native_8c549235d1a8ab27)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8c549235d1a8ab27)]
    #[bench::alternating(args = (10usize), setup = setup_native_8c549235d1a8ab27)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8c549235d1a8ab27)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8c549235d1a8ab27)]
    fn native_8c549235d1a8ab27(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8c549235d1a8ab27"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8c549235d1a8ab27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8C549235D1A8AB27,
        GROUP_NAME,
        "count_rust_p_revs_w_p_8c549235d1a8ab27"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8c549235d1a8ab27)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8c549235d1a8ab27)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8c549235d1a8ab27)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8c549235d1a8ab27)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8c549235d1a8ab27)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8c549235d1a8ab27)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8c549235d1a8ab27)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8c549235d1a8ab27)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8c549235d1a8ab27)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8c549235d1a8ab27)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8c549235d1a8ab27)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8c549235d1a8ab27)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8c549235d1a8ab27)]
    fn reference_8c549235d1a8ab27(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8c549235d1a8ab27"
        );
        std::hint::black_box(result)
    }
    fn setup_native_45369d4d14ad1797(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_45369D4D14AD1797,
        GROUP_NAME,
        "count_rust_https_openhm_xyz_a_45369d4d14ad1797"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_45369d4d14ad1797)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_45369d4d14ad1797)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_45369d4d14ad1797)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_45369d4d14ad1797)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_45369d4d14ad1797)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_45369d4d14ad1797)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_45369d4d14ad1797)]
    #[bench::zero_run(args = (7usize), setup = setup_native_45369d4d14ad1797)]
    #[bench::space_run(args = (8usize), setup = setup_native_45369d4d14ad1797)]
    #[bench::newline_run(args = (9usize), setup = setup_native_45369d4d14ad1797)]
    #[bench::alternating(args = (10usize), setup = setup_native_45369d4d14ad1797)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_45369d4d14ad1797)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_45369d4d14ad1797)]
    fn native_45369d4d14ad1797(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_45369d4d14ad1797"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_45369d4d14ad1797(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_45369D4D14AD1797,
        GROUP_NAME,
        "count_rust_https_openhm_xyz_a_45369d4d14ad1797"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_45369d4d14ad1797)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_45369d4d14ad1797)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_45369d4d14ad1797)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_45369d4d14ad1797)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_45369d4d14ad1797)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_45369d4d14ad1797)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_45369d4d14ad1797)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_45369d4d14ad1797)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_45369d4d14ad1797)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_45369d4d14ad1797)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_45369d4d14ad1797)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_45369d4d14ad1797)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_45369d4d14ad1797)]
    fn reference_45369d4d14ad1797(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_45369d4d14ad1797"
        );
        std::hint::black_box(result)
    }
    fn setup_native_86f30db2742701a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_86F30DB2742701A1,
        GROUP_NAME,
        "count_rust_go_s_d_d_86f30db2742701a1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_86f30db2742701a1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_86f30db2742701a1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_86f30db2742701a1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_86f30db2742701a1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_86f30db2742701a1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_86f30db2742701a1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_86f30db2742701a1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_86f30db2742701a1)]
    #[bench::space_run(args = (8usize), setup = setup_native_86f30db2742701a1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_86f30db2742701a1)]
    #[bench::alternating(args = (10usize), setup = setup_native_86f30db2742701a1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_86f30db2742701a1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_86f30db2742701a1)]
    fn native_86f30db2742701a1(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_86f30db2742701a1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_86f30db2742701a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_86F30DB2742701A1,
        GROUP_NAME,
        "count_rust_go_s_d_d_86f30db2742701a1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_86f30db2742701a1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_86f30db2742701a1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_86f30db2742701a1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_86f30db2742701a1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_86f30db2742701a1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_86f30db2742701a1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_86f30db2742701a1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_86f30db2742701a1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_86f30db2742701a1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_86f30db2742701a1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_86f30db2742701a1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_86f30db2742701a1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_86f30db2742701a1)]
    fn reference_86f30db2742701a1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_86f30db2742701a1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3c3f527748155c51(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3C3F527748155C51,
        GROUP_NAME,
        "count_rust_svg_s_3c3f527748155c51"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3c3f527748155c51)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3c3f527748155c51)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3c3f527748155c51)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3c3f527748155c51)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3c3f527748155c51)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3c3f527748155c51)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3c3f527748155c51)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3c3f527748155c51)]
    #[bench::space_run(args = (8usize), setup = setup_native_3c3f527748155c51)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3c3f527748155c51)]
    #[bench::alternating(args = (10usize), setup = setup_native_3c3f527748155c51)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3c3f527748155c51)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3c3f527748155c51)]
    fn native_3c3f527748155c51(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3c3f527748155c51"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3c3f527748155c51(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3C3F527748155C51,
        GROUP_NAME,
        "count_rust_svg_s_3c3f527748155c51"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3c3f527748155c51)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3c3f527748155c51)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3c3f527748155c51)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3c3f527748155c51)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3c3f527748155c51)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3c3f527748155c51)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3c3f527748155c51)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3c3f527748155c51)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3c3f527748155c51)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3c3f527748155c51)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3c3f527748155c51)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3c3f527748155c51)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3c3f527748155c51)]
    fn reference_3c3f527748155c51(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3c3f527748155c51"
        );
        std::hint::black_box(result)
    }
    fn setup_native_247874b1a2b2653d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_247874B1A2B2653D,
        GROUP_NAME,
        "count_rust_s_get_post_put_247874b1a2b2653d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_247874b1a2b2653d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_247874b1a2b2653d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_247874b1a2b2653d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_247874b1a2b2653d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_247874b1a2b2653d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_247874b1a2b2653d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_247874b1a2b2653d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_247874b1a2b2653d)]
    #[bench::space_run(args = (8usize), setup = setup_native_247874b1a2b2653d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_247874b1a2b2653d)]
    #[bench::alternating(args = (10usize), setup = setup_native_247874b1a2b2653d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_247874b1a2b2653d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_247874b1a2b2653d)]
    fn native_247874b1a2b2653d(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_247874b1a2b2653d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_247874b1a2b2653d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_247874B1A2B2653D,
        GROUP_NAME,
        "count_rust_s_get_post_put_247874b1a2b2653d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_247874b1a2b2653d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_247874b1a2b2653d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_247874b1a2b2653d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_247874b1a2b2653d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_247874b1a2b2653d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_247874b1a2b2653d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_247874b1a2b2653d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_247874b1a2b2653d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_247874b1a2b2653d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_247874b1a2b2653d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_247874b1a2b2653d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_247874b1a2b2653d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_247874b1a2b2653d)]
    fn reference_247874b1a2b2653d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_247874b1a2b2653d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_71c0fbc58d1752aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_71C0FBC58D1752AA,
        GROUP_NAME,
        "count_rust_mainpicture_mainstereoscopic_71c0fbc58d1752aa"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_71c0fbc58d1752aa)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_71c0fbc58d1752aa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_71c0fbc58d1752aa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_71c0fbc58d1752aa)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_71c0fbc58d1752aa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_71c0fbc58d1752aa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_71c0fbc58d1752aa)]
    #[bench::zero_run(args = (7usize), setup = setup_native_71c0fbc58d1752aa)]
    #[bench::space_run(args = (8usize), setup = setup_native_71c0fbc58d1752aa)]
    #[bench::newline_run(args = (9usize), setup = setup_native_71c0fbc58d1752aa)]
    #[bench::alternating(args = (10usize), setup = setup_native_71c0fbc58d1752aa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_71c0fbc58d1752aa)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_71c0fbc58d1752aa)]
    fn native_71c0fbc58d1752aa(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_71c0fbc58d1752aa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_71c0fbc58d1752aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_71C0FBC58D1752AA,
        GROUP_NAME,
        "count_rust_mainpicture_mainstereoscopic_71c0fbc58d1752aa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_71c0fbc58d1752aa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_71c0fbc58d1752aa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_71c0fbc58d1752aa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_71c0fbc58d1752aa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_71c0fbc58d1752aa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_71c0fbc58d1752aa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_71c0fbc58d1752aa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_71c0fbc58d1752aa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_71c0fbc58d1752aa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_71c0fbc58d1752aa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_71c0fbc58d1752aa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_71c0fbc58d1752aa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_71c0fbc58d1752aa)]
    fn reference_71c0fbc58d1752aa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_71c0fbc58d1752aa"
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
                criterion::BenchmarkId::new(NATIVE_A9F9BC3E7DAACA42.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a9f9bc3e7daaca42(regime);
                    bencher.iter(|| native_a9f9bc3e7daaca42(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A9F9BC3E7DAACA42.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a9f9bc3e7daaca42(regime);
                    bencher.iter(|| reference_a9f9bc3e7daaca42(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FC58739FD7F0C7AE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fc58739fd7f0c7ae(regime);
                    bencher.iter(|| native_fc58739fd7f0c7ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FC58739FD7F0C7AE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fc58739fd7f0c7ae(regime);
                    bencher.iter(|| reference_fc58739fd7f0c7ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A1729D520DCD69F5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a1729d520dcd69f5(regime);
                    bencher.iter(|| native_a1729d520dcd69f5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A1729D520DCD69F5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a1729d520dcd69f5(regime);
                    bencher.iter(|| reference_a1729d520dcd69f5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_46E40F9F19F82271.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_46e40f9f19f82271(regime);
                    bencher.iter(|| native_46e40f9f19f82271(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_46E40F9F19F82271.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_46e40f9f19f82271(regime);
                    bencher.iter(|| reference_46e40f9f19f82271(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9D6AA4CEA25EA298.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9d6aa4cea25ea298(regime);
                    bencher.iter(|| native_9d6aa4cea25ea298(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9D6AA4CEA25EA298.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9d6aa4cea25ea298(regime);
                    bencher.iter(|| reference_9d6aa4cea25ea298(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_24B2F5685D712DD1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_24b2f5685d712dd1(regime);
                    bencher.iter(|| native_24b2f5685d712dd1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_24B2F5685D712DD1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_24b2f5685d712dd1(regime);
                    bencher.iter(|| reference_24b2f5685d712dd1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_42E94E2D1A4CECDD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_42e94e2d1a4cecdd(regime);
                    bencher.iter(|| native_42e94e2d1a4cecdd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_42E94E2D1A4CECDD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_42e94e2d1a4cecdd(regime);
                    bencher.iter(|| reference_42e94e2d1a4cecdd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F0955EBED615CBD6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f0955ebed615cbd6(regime);
                    bencher.iter(|| native_f0955ebed615cbd6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F0955EBED615CBD6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f0955ebed615cbd6(regime);
                    bencher.iter(|| reference_f0955ebed615cbd6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6759EA79F19FB0DD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6759ea79f19fb0dd(regime);
                    bencher.iter(|| native_6759ea79f19fb0dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6759EA79F19FB0DD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6759ea79f19fb0dd(regime);
                    bencher.iter(|| reference_6759ea79f19fb0dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_16410995762FAD28.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_16410995762fad28(regime);
                    bencher.iter(|| native_16410995762fad28(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_16410995762FAD28.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_16410995762fad28(regime);
                    bencher.iter(|| reference_16410995762fad28(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B59E2814A0D9A45C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b59e2814a0d9a45c(regime);
                    bencher.iter(|| native_b59e2814a0d9a45c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B59E2814A0D9A45C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b59e2814a0d9a45c(regime);
                    bencher.iter(|| reference_b59e2814a0d9a45c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DDD7C74B67B2BC1E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ddd7c74b67b2bc1e(regime);
                    bencher.iter(|| native_ddd7c74b67b2bc1e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DDD7C74B67B2BC1E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ddd7c74b67b2bc1e(regime);
                    bencher.iter(|| reference_ddd7c74b67b2bc1e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DE1B501A3B4D4B91.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_de1b501a3b4d4b91(regime);
                    bencher.iter(|| native_de1b501a3b4d4b91(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DE1B501A3B4D4B91.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_de1b501a3b4d4b91(regime);
                    bencher.iter(|| reference_de1b501a3b4d4b91(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B7D9A48141254258.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b7d9a48141254258(regime);
                    bencher.iter(|| native_b7d9a48141254258(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B7D9A48141254258.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b7d9a48141254258(regime);
                    bencher.iter(|| reference_b7d9a48141254258(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_106C44A32B3E295E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_106c44a32b3e295e(regime);
                    bencher.iter(|| native_106c44a32b3e295e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_106C44A32B3E295E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_106c44a32b3e295e(regime);
                    bencher.iter(|| reference_106c44a32b3e295e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_28F2052D2156AC32.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_28f2052d2156ac32(regime);
                    bencher.iter(|| native_28f2052d2156ac32(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_28F2052D2156AC32.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_28f2052d2156ac32(regime);
                    bencher.iter(|| reference_28f2052d2156ac32(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_53773F420EEB879A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_53773f420eeb879a(regime);
                    bencher.iter(|| native_53773f420eeb879a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_53773F420EEB879A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_53773f420eeb879a(regime);
                    bencher.iter(|| reference_53773f420eeb879a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_72005D47D8A976E6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_72005d47d8a976e6(regime);
                    bencher.iter(|| native_72005d47d8a976e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_72005D47D8A976E6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_72005d47d8a976e6(regime);
                    bencher.iter(|| reference_72005d47d8a976e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E6872F5185BBBD6A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e6872f5185bbbd6a(regime);
                    bencher.iter(|| native_e6872f5185bbbd6a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E6872F5185BBBD6A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e6872f5185bbbd6a(regime);
                    bencher.iter(|| reference_e6872f5185bbbd6a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B088215C36191DB2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b088215c36191db2(regime);
                    bencher.iter(|| native_b088215c36191db2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B088215C36191DB2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b088215c36191db2(regime);
                    bencher.iter(|| reference_b088215c36191db2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_11DFA627EE0AC1C2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_11dfa627ee0ac1c2(regime);
                    bencher.iter(|| native_11dfa627ee0ac1c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_11DFA627EE0AC1C2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_11dfa627ee0ac1c2(regime);
                    bencher.iter(|| reference_11dfa627ee0ac1c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_79D4421F8822B442.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_79d4421f8822b442(regime);
                    bencher.iter(|| native_79d4421f8822b442(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_79D4421F8822B442.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_79d4421f8822b442(regime);
                    bencher.iter(|| reference_79d4421f8822b442(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_61A87D44E5D850BC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_61a87d44e5d850bc(regime);
                    bencher.iter(|| native_61a87d44e5d850bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_61A87D44E5D850BC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_61a87d44e5d850bc(regime);
                    bencher.iter(|| reference_61a87d44e5d850bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_99E812430DD780CD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_99e812430dd780cd(regime);
                    bencher.iter(|| native_99e812430dd780cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_99E812430DD780CD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_99e812430dd780cd(regime);
                    bencher.iter(|| reference_99e812430dd780cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CE9D1CB09E15D8C4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ce9d1cb09e15d8c4(regime);
                    bencher.iter(|| native_ce9d1cb09e15d8c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CE9D1CB09E15D8C4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ce9d1cb09e15d8c4(regime);
                    bencher.iter(|| reference_ce9d1cb09e15d8c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_77316227ADE4E41B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_77316227ade4e41b(regime);
                    bencher.iter(|| native_77316227ade4e41b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_77316227ADE4E41B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_77316227ade4e41b(regime);
                    bencher.iter(|| reference_77316227ade4e41b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8C549235D1A8AB27.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8c549235d1a8ab27(regime);
                    bencher.iter(|| native_8c549235d1a8ab27(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8C549235D1A8AB27.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8c549235d1a8ab27(regime);
                    bencher.iter(|| reference_8c549235d1a8ab27(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_45369D4D14AD1797.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_45369d4d14ad1797(regime);
                    bencher.iter(|| native_45369d4d14ad1797(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_45369D4D14AD1797.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_45369d4d14ad1797(regime);
                    bencher.iter(|| reference_45369d4d14ad1797(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_86F30DB2742701A1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_86f30db2742701a1(regime);
                    bencher.iter(|| native_86f30db2742701a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_86F30DB2742701A1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_86f30db2742701a1(regime);
                    bencher.iter(|| reference_86f30db2742701a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3C3F527748155C51.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3c3f527748155c51(regime);
                    bencher.iter(|| native_3c3f527748155c51(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3C3F527748155C51.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3c3f527748155c51(regime);
                    bencher.iter(|| reference_3c3f527748155c51(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_247874B1A2B2653D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_247874b1a2b2653d(regime);
                    bencher.iter(|| native_247874b1a2b2653d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_247874B1A2B2653D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_247874b1a2b2653d(regime);
                    bencher.iter(|| reference_247874b1a2b2653d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_71C0FBC58D1752AA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_71c0fbc58d1752aa(regime);
                    bencher.iter(|| native_71c0fbc58d1752aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_71C0FBC58D1752AA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_71c0fbc58d1752aa(regime);
                    bencher.iter(|| reference_71c0fbc58d1752aa(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_A9F9BC3E7DAACA42 , REFERENCE_A9F9BC3E7DAACA42 , NATIVE_FC58739FD7F0C7AE , REFERENCE_FC58739FD7F0C7AE , NATIVE_A1729D520DCD69F5 , REFERENCE_A1729D520DCD69F5 , NATIVE_46E40F9F19F82271 , REFERENCE_46E40F9F19F82271 , NATIVE_9D6AA4CEA25EA298 , REFERENCE_9D6AA4CEA25EA298 , NATIVE_24B2F5685D712DD1 , REFERENCE_24B2F5685D712DD1 , NATIVE_42E94E2D1A4CECDD , REFERENCE_42E94E2D1A4CECDD , NATIVE_F0955EBED615CBD6 , REFERENCE_F0955EBED615CBD6 , NATIVE_6759EA79F19FB0DD , REFERENCE_6759EA79F19FB0DD , NATIVE_16410995762FAD28 , REFERENCE_16410995762FAD28 , NATIVE_B59E2814A0D9A45C , REFERENCE_B59E2814A0D9A45C , NATIVE_DDD7C74B67B2BC1E , REFERENCE_DDD7C74B67B2BC1E , NATIVE_DE1B501A3B4D4B91 , REFERENCE_DE1B501A3B4D4B91 , NATIVE_B7D9A48141254258 , REFERENCE_B7D9A48141254258 , NATIVE_106C44A32B3E295E , REFERENCE_106C44A32B3E295E , NATIVE_28F2052D2156AC32 , REFERENCE_28F2052D2156AC32 , NATIVE_53773F420EEB879A , REFERENCE_53773F420EEB879A , NATIVE_72005D47D8A976E6 , REFERENCE_72005D47D8A976E6 , NATIVE_E6872F5185BBBD6A , REFERENCE_E6872F5185BBBD6A , NATIVE_B088215C36191DB2 , REFERENCE_B088215C36191DB2 , NATIVE_11DFA627EE0AC1C2 , REFERENCE_11DFA627EE0AC1C2 , NATIVE_79D4421F8822B442 , REFERENCE_79D4421F8822B442 , NATIVE_61A87D44E5D850BC , REFERENCE_61A87D44E5D850BC , NATIVE_99E812430DD780CD , REFERENCE_99E812430DD780CD , NATIVE_CE9D1CB09E15D8C4 , REFERENCE_CE9D1CB09E15D8C4 , NATIVE_77316227ADE4E41B , REFERENCE_77316227ADE4E41B , NATIVE_8C549235D1A8AB27 , REFERENCE_8C549235D1A8AB27 , NATIVE_45369D4D14AD1797 , REFERENCE_45369D4D14AD1797 , NATIVE_86F30DB2742701A1 , REFERENCE_86F30DB2742701A1 , NATIVE_3C3F527748155C51 , REFERENCE_3C3F527748155C51 , NATIVE_247874B1A2B2653D , REFERENCE_247874B1A2B2653D , NATIVE_71C0FBC58D1752AA , REFERENCE_71C0FBC58D1752AA] , } , } ,);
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
