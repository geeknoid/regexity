//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_repeat_unicode_010";
regexity::regex!(
    Native0,
    "call\\s+the\\s+\\w+\\s+tool\\s+with\\s+customer_id\\s*=",
    dialect = Python
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "call\\s+the\\s+\\w+\\s+tool\\s+with\\s+customer_id\\s*=",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "<div[^>]+typeof=\"Clip\"[^>]+resource=\"([^\"]+)\"",
    dialect = Python
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "<div[^>]+typeof=\"Clip\"[^>]+resource=\"([^\"]+)\"",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "<param[^>]+name=\"playlist\"[^>]+value=\"([^\"]+)\"",
    dialect = Python
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "<param[^>]+name=\"playlist\"[^>]+value=\"([^\"]+)\"",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "<b>[^<]+</b><br[^>]+/>", dialect = Python);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "<b>[^<]+</b><br[^>]+/>", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "<span[^<]+<[^<]+>", dialect = Python);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "<span[^<]+<[^<]+>", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "arn:.+:cloudtrail:.+:\\d{12}:trail/.+",
    dialect = Python
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "arn:.+:cloudtrail:.+:\\d{12}:trail/.+",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "-arch\\s+ppc\\w*\\s", dialect = Python);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "-arch\\s+ppc\\w*\\s", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "(?s)<[^>]+class=\"player\"[^>]*>",
    dialect = Python
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "(?s)<[^>]+class=\"player\"[^>]*>", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "/v1/runs/[^/]+/resume/?", dialect = Python);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "/v1/runs/[^/]+/resume/?", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "/v1/threads/[^/]+/runs(?:/stream)?/?",
    dialect = Python
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "/v1/threads/[^/]+/runs(?:/stream)?/?",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "(?x)customBC\\.createVideo\\(\n                .*?                                                  # skipping width and height\n                [\"\\'](?P<playerID>\\d+)[\"\\']\\s*,\\s*                   # playerID\n                [\"\\'](?P<playerKey>AQ[^\"\\']{48})[^\"\\']*[\"\\']\\s*,\\s*  # playerKey begins with AQ and is 50 characters\n                                                                     # in length, however it's appended to itself\n                                                                     # in places, so truncate\n                [\"\\'](?P<videoID>\\d+)[\"\\']                           # @videoPlayer\n            ",
    dialect = Python
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "(?x)customBC\\.createVideo\\(\n                .*?                                                  # skipping width and height\n                [\"\\'](?P<playerID>\\d+)[\"\\']\\s*,\\s*                   # playerID\n                [\"\\'](?P<playerKey>AQ[^\"\\']{48})[^\"\\']*[\"\\']\\s*,\\s*  # playerKey begins with AQ and is 50 characters\n                                                                     # in length, however it's appended to itself\n                                                                     # in places, so truncate\n                [\"\\'](?P<videoID>\\d+)[\"\\']                           # @videoPlayer\n            ",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "Microsoft .*? - (\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Python
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "Microsoft .*? - (\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "<li class=\"lecture-preview\">\\s*?<a target=\"_blank\" href=\"([^\"]+)\">",
    dialect = Python
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "<li class=\"lecture-preview\">\\s*?<a target=\"_blank\" href=\"([^\"]+)\">",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "<a.*?>(.*?)</a>", dialect = Python);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "<a.*?>(.*?)</a>", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "<!-- only-mkdocs -->.*?<!-- /only-mkdocs -->",
    dialect = Python
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "<!-- only-mkdocs -->.*?<!-- /only-mkdocs -->",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "\\x01.*?\\x02", dialect = Python);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "\\x01.*?\\x02", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "<script.*?</script>", dialect = Python);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "<script.*?</script>", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "href=\".*?\"", dialect = Python);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "href=\".*?\"", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "<style.*?</style>", dialect = Python);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "<style.*?</style>", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "<\\?xml.*?\\?>", dialect = Python);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "<\\?xml.*?\\?>", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "<tool_call>.*?</tool_call>", dialect = Python);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "<tool_call>.*?</tool_call>", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "<meta.*?charset=[\"\\']*(.+?)[\"\\'>]",
    dialect = Python
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "<meta.*?charset=[\"\\']*(.+?)[\"\\'>]",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "<meta.*?content=[\"\\']*;?charset=(.+?)[\"\\'>]",
    dialect = Python
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "<meta.*?content=[\"\\']*;?charset=(.+?)[\"\\'>]",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "Memory[\\ :=]*([0-9]*).*MB.*", dialect = Python);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "Memory[\\ :=]*([0-9]*).*MB.*", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "%[-_0^#]*[0-9]*([OE]?[:\\\\]?.?)",
    dialect = Python
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "%[-_0^#]*[0-9]*([OE]?[:\\\\]?.?)", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "\n    [ \\t]*\n    [^\\s#\\\\]    # if we match, m.end()-1 is the interesting char\n",
    dialect = Python
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "\n    [ \\t]*\n    [^\\s#\\\\]    # if we match, m.end()-1 is the interesting char\n",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "<\\s*((.*?))\\s*>", dialect = Python);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "<\\s*((.*?))\\s*>", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "</\\s*([a-zA-Z][-.a-zA-Z0-9:_]*)\\s*>",
    dialect = Python
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "</\\s*([a-zA-Z][-.a-zA-Z0-9:_]*)\\s*>",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "<\\s*(\\w[\\w\\d]*)\\s*>", dialect = Python);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "<\\s*(\\w[\\w\\d]*)\\s*>", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "<\\s*(\\w[\\w\\d]*)\\s*=\\s*(.*?)\\s*>",
    dialect = Python
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "<\\s*(\\w[\\w\\d]*)\\s*=\\s*(.*?)\\s*>",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "\\(\\s*(\\*|:)\\s*\\)", dialect = Python);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "\\(\\s*(\\*|:)\\s*\\)", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "agent\\(\\s*([a-z0-9_-]+)", dialect = Python);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "agent\\(\\s*([a-z0-9_-]+)", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 15588usize,
        id: "214e5ce84dffe760",
        pattern: "call\\s+the\\s+\\w+\\s+tool\\s+with\\s+customer_id\\s*=",
        engine: "Python re",
        url: "https://github.com/anjijava16/account_check_agentic_orchestrator/blob/82d048c80f59fd885fe496d41f28aa74b8332b60/app/security/guardrails.py#L35",
        dialect: "python",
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
        index: 4386usize,
        id: "9671e8cf8f3b2375",
        pattern: "<div[^>]+typeof=\"Clip\"[^>]+resource=\"([^\"]+)\"",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/extractor/bbc.py#L1555",
        dialect: "python",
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
        index: 4440usize,
        id: "a09e4bfff5ad8998",
        pattern: "<param[^>]+name=\"playlist\"[^>]+value=\"([^\"]+)\"",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/extractor/bbc.py#L970",
        dialect: "python",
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
        index: 4367usize,
        id: "1a3857761b198923",
        pattern: "<b>[^<]+</b><br[^>]+/>",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/extractor/camfm.py#L79",
        dialect: "python",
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
        index: 4464usize,
        id: "b116538485624e8d",
        pattern: "<span[^<]+<[^<]+>",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/extractor/camfm.py#L68",
        dialect: "python",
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
        index: 13080usize,
        id: "9fb6ff261c7dd5b2",
        pattern: "arn:.+:cloudtrail:.+:\\d{12}:trail/.+",
        engine: "Python re",
        url: "https://github.com/aws/aws-cli/blob/5ad8dc60682d72edf21be96f0a591402f91ee45e/awscli/customizations/cloudtrail/validation.py#L93",
        dialect: "python",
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
        index: 3390usize,
        id: "dac0ead9a6fce881",
        pattern: "-arch\\s+ppc\\w*\\s",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/_osx_support.py#L309",
        dialect: "python",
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
        index: 1720usize,
        id: "afcd849810192e1d",
        pattern: "(?s)<[^>]+class=\"player\"[^>]*>",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/extractor/bfi.py#L27",
        dialect: "python",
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
        index: 15408usize,
        id: "40144093e3695701",
        pattern: "/v1/runs/[^/]+/resume/?",
        engine: "Python re",
        url: "https://github.com/icey1287/SuperMew/blob/23f8f14970954d50ab5c3f7af97919935cccde4d/backend/rate_limits/policy.py#L104",
        dialect: "python",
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
        index: 15407usize,
        id: "057f914e7f8f8367",
        pattern: "/v1/threads/[^/]+/runs(?:/stream)?/?",
        engine: "Python re",
        url: "https://github.com/icey1287/SuperMew/blob/23f8f14970954d50ab5c3f7af97919935cccde4d/backend/rate_limits/policy.py#L99",
        dialect: "python",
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
        index: 1779usize,
        id: "c87a275157e8c994",
        pattern: "(?x)customBC\\.createVideo\\(\n                .*?                                                  # skipping width and height\n                [\"\\'](?P<playerID>\\d+)[\"\\']\\s*,\\s*                   # playerID\n                [\"\\'](?P<playerKey>AQ[^\"\\']{48})[^\"\\']*[\"\\']\\s*,\\s*  # playerKey begins with AQ and is 50 characters\n                                                                     # in length, however it's appended to itself\n                                                                     # in places, so truncate\n                [\"\\'](?P<videoID>\\d+)[\"\\']                           # @videoPlayer\n            ",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/extractor/brightcove.py#L376",
        dialect: "python",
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
        index: 4970usize,
        id: "794378d58d6db631",
        pattern: "Microsoft .*? - (\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+)",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/dialects/mssql/mssqlpython.py#L211",
        dialect: "python",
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
        index: 4409usize,
        id: "306fc9a0ab1fbe86",
        pattern: "<li class=\"lecture-preview\">\\s*?<a target=\"_blank\" href=\"([^\"]+)\">",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/extractor/academicearth.py#L28",
        dialect: "python",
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
        index: 14994usize,
        id: "bc50efa47dfcf24f",
        pattern: "<a.*?>(.*?)</a>",
        engine: "Python re",
        url: "https://github.com/Nixtla/utilsforecast/blob/f259f37a1c0df643722e8831441353ea9a104003/docs/to_mdx.py#L8",
        dialect: "python",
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
        index: 4201usize,
        id: "385cdaac63bee477",
        pattern: "<!-- only-mkdocs -->.*?<!-- /only-mkdocs -->",
        engine: "Python re",
        url: "https://github.com/fastapi/fastapi/blob/9a8a13f50f710c2f31845182a277a0b6dba8e146/scripts/docs.py#L369",
        dialect: "python",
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
        index: 8404usize,
        id: "41a78e62723acb5d",
        pattern: "\\x01.*?\\x02",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/_pyrepl/utils.py#L23",
        dialect: "python",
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
        index: 4453usize,
        id: "8c333e341059530f",
        pattern: "<script.*?</script>",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/search/__init__.py#L236",
        dialect: "python",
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
        index: 13360usize,
        id: "8f640fb468067bf2",
        pattern: "href=\".*?\"",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/ext/graphviz.py#L52",
        dialect: "python",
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
        index: 4469usize,
        id: "9e0ae93da42c3979",
        pattern: "<style.*?</style>",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/search/__init__.py#L230",
        dialect: "python",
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
        index: 14926usize,
        id: "ad661b0f2b444f65",
        pattern: "<\\?xml.*?\\?>",
        engine: "Python re",
        url: "https://github.com/django-tastypie/django-tastypie/blob/7832e56fc766a9c791f6e066942fbc06da13921e/tastypie/serializers.py#L41",
        dialect: "python",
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
        index: 15594usize,
        id: "e5133b4e3a9acfe3",
        pattern: "<tool_call>.*?</tool_call>",
        engine: "Python re",
        url: "https://github.com/netpreme/vllm_xmem/blob/47dafbbe91d681498347edbb949ed0b354cec923/vllm/tool_parsers/glm4_moe_tool_parser.py#L68",
        dialect: "python",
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
        index: 4421usize,
        id: "bb60895384e9c12f",
        pattern: "<meta.*?charset=[\"\\']*(.+?)[\"\\'>]",
        engine: "Python re",
        url: "https://github.com/psf/requests/blob/5460f467b02e49471c0fd6cfc9ca0adab6351f98/src/requests/utils.py#L536",
        dialect: "python",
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
        index: 4422usize,
        id: "48d8528444263b1d",
        pattern: "<meta.*?content=[\"\\']*;?charset=(.+?)[\"\\'>]",
        engine: "Python re",
        url: "https://github.com/psf/requests/blob/5460f467b02e49471c0fd6cfc9ca0adab6351f98/src/requests/utils.py#L537",
        dialect: "python",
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
        index: 4969usize,
        id: "29e29ca7d81f9c03",
        pattern: "Memory[\\ :=]*([0-9]*).*MB.*",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/module_utils/facts/hardware/hpux.py#L132",
        dialect: "python",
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
        index: 392usize,
        id: "c198f8f832c8d4d1",
        pattern: "%[-_0^#]*[0-9]*([OE]?[:\\\\]?.?)",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/_strptime.py#L482",
        dialect: "python",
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
        index: 49usize,
        id: "56e60612edb5c212",
        pattern: "\n    [ \\t]*\n    [^\\s#\\\\]    # if we match, m.end()-1 is the interesting char\n",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/idlelib/pyparse.py#L74",
        dialect: "python",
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
        index: 4335usize,
        id: "3ca91abd34b69f3e",
        pattern: "<\\s*((.*?))\\s*>",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/_src_pyf.py#L85",
        dialect: "python",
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
        index: 4281usize,
        id: "6afad111c9362637",
        pattern: "</\\s*([a-zA-Z][-.a-zA-Z0-9:_]*)\\s*>",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/html/parser.py#L89",
        dialect: "python",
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
        index: 4337usize,
        id: "c06354c00e8583d2",
        pattern: "<\\s*(\\w[\\w\\d]*)\\s*>",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/_src_pyf.py#L83",
        dialect: "python",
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
        index: 4336usize,
        id: "ef7267d907b4ec71",
        pattern: "<\\s*(\\w[\\w\\d]*)\\s*=\\s*(.*?)\\s*>",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/_src_pyf.py#L84",
        dialect: "python",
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
        index: 6536usize,
        id: "938aaeeec8f11cb5",
        pattern: "\\(\\s*(\\*|:)\\s*\\)",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/capi_maps.py#L279",
        dialect: "python",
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
        index: 15121usize,
        id: "faa00320cd818a3b",
        pattern: "agent\\(\\s*([a-z0-9_-]+)",
        engine: "Python re",
        url: "https://github.com/robford-brookai/pulse/blob/148d467d8582d92849fff2a1c44ba03fc90ba2b3/scripts/workflow.py#L35",
        dialect: "python",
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
    fn setup_native_214e5ce84dffe760(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_214E5CE84DFFE760,
        GROUP_NAME,
        "count_python_call_s_the_s_214e5ce84dffe760"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_214e5ce84dffe760)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_214e5ce84dffe760)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_214e5ce84dffe760)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_214e5ce84dffe760)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_214e5ce84dffe760)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_214e5ce84dffe760)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_214e5ce84dffe760)]
    #[bench::zero_run(args = (7usize), setup = setup_native_214e5ce84dffe760)]
    #[bench::space_run(args = (8usize), setup = setup_native_214e5ce84dffe760)]
    #[bench::newline_run(args = (9usize), setup = setup_native_214e5ce84dffe760)]
    #[bench::alternating(args = (10usize), setup = setup_native_214e5ce84dffe760)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_214e5ce84dffe760)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_214e5ce84dffe760)]
    fn native_214e5ce84dffe760(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_214e5ce84dffe760"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_214e5ce84dffe760(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_214E5CE84DFFE760,
        GROUP_NAME,
        "count_rust_call_s_the_s_214e5ce84dffe760"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_214e5ce84dffe760)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_214e5ce84dffe760)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_214e5ce84dffe760)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_214e5ce84dffe760)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_214e5ce84dffe760)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_214e5ce84dffe760)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_214e5ce84dffe760)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_214e5ce84dffe760)]
    #[bench::space_run(args = (8usize), setup = setup_rust_214e5ce84dffe760)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_214e5ce84dffe760)]
    #[bench::alternating(args = (10usize), setup = setup_rust_214e5ce84dffe760)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_214e5ce84dffe760)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_214e5ce84dffe760)]
    fn rust_214e5ce84dffe760(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_214e5ce84dffe760"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_214e5ce84dffe760(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_214E5CE84DFFE760,
        GROUP_NAME,
        "count_rust_call_s_the_s_214e5ce84dffe760"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_214e5ce84dffe760)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_214e5ce84dffe760)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_214e5ce84dffe760)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_214e5ce84dffe760)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_214e5ce84dffe760)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_214e5ce84dffe760)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_214e5ce84dffe760)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_214e5ce84dffe760)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_214e5ce84dffe760)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_214e5ce84dffe760)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_214e5ce84dffe760)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_214e5ce84dffe760)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_214e5ce84dffe760)]
    fn reference_214e5ce84dffe760(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_214e5ce84dffe760"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9671e8cf8f3b2375(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9671E8CF8F3B2375,
        GROUP_NAME,
        "count_python_div_typeof_clip_resource_9671e8cf8f3b2375"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9671e8cf8f3b2375)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9671e8cf8f3b2375)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9671e8cf8f3b2375)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9671e8cf8f3b2375)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9671e8cf8f3b2375)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9671e8cf8f3b2375)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9671e8cf8f3b2375)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9671e8cf8f3b2375)]
    #[bench::space_run(args = (8usize), setup = setup_native_9671e8cf8f3b2375)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9671e8cf8f3b2375)]
    #[bench::alternating(args = (10usize), setup = setup_native_9671e8cf8f3b2375)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9671e8cf8f3b2375)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9671e8cf8f3b2375)]
    fn native_9671e8cf8f3b2375(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9671e8cf8f3b2375"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9671e8cf8f3b2375(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9671E8CF8F3B2375,
        GROUP_NAME,
        "count_rust_div_typeof_clip_resource_9671e8cf8f3b2375"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9671e8cf8f3b2375)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9671e8cf8f3b2375)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9671e8cf8f3b2375)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9671e8cf8f3b2375)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9671e8cf8f3b2375)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9671e8cf8f3b2375)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9671e8cf8f3b2375)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9671e8cf8f3b2375)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9671e8cf8f3b2375)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9671e8cf8f3b2375)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9671e8cf8f3b2375)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9671e8cf8f3b2375)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9671e8cf8f3b2375)]
    fn rust_9671e8cf8f3b2375(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9671e8cf8f3b2375"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9671e8cf8f3b2375(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9671E8CF8F3B2375,
        GROUP_NAME,
        "count_rust_div_typeof_clip_resource_9671e8cf8f3b2375"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9671e8cf8f3b2375)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9671e8cf8f3b2375)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9671e8cf8f3b2375)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9671e8cf8f3b2375)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9671e8cf8f3b2375)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9671e8cf8f3b2375)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9671e8cf8f3b2375)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9671e8cf8f3b2375)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9671e8cf8f3b2375)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9671e8cf8f3b2375)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9671e8cf8f3b2375)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9671e8cf8f3b2375)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9671e8cf8f3b2375)]
    fn reference_9671e8cf8f3b2375(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9671e8cf8f3b2375"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a09e4bfff5ad8998(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A09E4BFFF5AD8998,
        GROUP_NAME,
        "count_python_param_name_playlist_value_a09e4bfff5ad8998"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a09e4bfff5ad8998)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a09e4bfff5ad8998)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a09e4bfff5ad8998)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a09e4bfff5ad8998)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a09e4bfff5ad8998)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a09e4bfff5ad8998)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a09e4bfff5ad8998)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a09e4bfff5ad8998)]
    #[bench::space_run(args = (8usize), setup = setup_native_a09e4bfff5ad8998)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a09e4bfff5ad8998)]
    #[bench::alternating(args = (10usize), setup = setup_native_a09e4bfff5ad8998)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a09e4bfff5ad8998)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a09e4bfff5ad8998)]
    fn native_a09e4bfff5ad8998(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a09e4bfff5ad8998"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a09e4bfff5ad8998(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A09E4BFFF5AD8998,
        GROUP_NAME,
        "count_rust_param_name_playlist_value_a09e4bfff5ad8998"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a09e4bfff5ad8998)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a09e4bfff5ad8998)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a09e4bfff5ad8998)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a09e4bfff5ad8998)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a09e4bfff5ad8998)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a09e4bfff5ad8998)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a09e4bfff5ad8998)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a09e4bfff5ad8998)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a09e4bfff5ad8998)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a09e4bfff5ad8998)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a09e4bfff5ad8998)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a09e4bfff5ad8998)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a09e4bfff5ad8998)]
    fn rust_a09e4bfff5ad8998(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a09e4bfff5ad8998"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a09e4bfff5ad8998(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A09E4BFFF5AD8998,
        GROUP_NAME,
        "count_rust_param_name_playlist_value_a09e4bfff5ad8998"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a09e4bfff5ad8998)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a09e4bfff5ad8998)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a09e4bfff5ad8998)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a09e4bfff5ad8998)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a09e4bfff5ad8998)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a09e4bfff5ad8998)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a09e4bfff5ad8998)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a09e4bfff5ad8998)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a09e4bfff5ad8998)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a09e4bfff5ad8998)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a09e4bfff5ad8998)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a09e4bfff5ad8998)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a09e4bfff5ad8998)]
    fn reference_a09e4bfff5ad8998(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a09e4bfff5ad8998"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1a3857761b198923(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1A3857761B198923,
        GROUP_NAME,
        "count_rust_b_b_br_1a3857761b198923"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1a3857761b198923)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1a3857761b198923)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1a3857761b198923)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1a3857761b198923)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1a3857761b198923)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1a3857761b198923)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1a3857761b198923)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1a3857761b198923)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1a3857761b198923)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1a3857761b198923)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1a3857761b198923)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1a3857761b198923)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1a3857761b198923)]
    fn rust_1a3857761b198923(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1a3857761b198923"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1a3857761b198923(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1A3857761B198923,
        GROUP_NAME,
        "count_rust_b_b_br_1a3857761b198923"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1a3857761b198923)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1a3857761b198923)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1a3857761b198923)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1a3857761b198923)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1a3857761b198923)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1a3857761b198923)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1a3857761b198923)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1a3857761b198923)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1a3857761b198923)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1a3857761b198923)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1a3857761b198923)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1a3857761b198923)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1a3857761b198923)]
    fn reference_1a3857761b198923(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1a3857761b198923"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b116538485624e8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B116538485624E8D, GROUP_NAME, "count_rust_span_b116538485624e8d")]
    #[bench::empty(args = (0usize), setup = setup_rust_b116538485624e8d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b116538485624e8d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b116538485624e8d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b116538485624e8d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b116538485624e8d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b116538485624e8d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b116538485624e8d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b116538485624e8d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b116538485624e8d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b116538485624e8d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b116538485624e8d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b116538485624e8d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b116538485624e8d)]
    fn rust_b116538485624e8d(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b116538485624e8d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b116538485624e8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B116538485624E8D,
        GROUP_NAME,
        "count_rust_span_b116538485624e8d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b116538485624e8d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b116538485624e8d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b116538485624e8d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b116538485624e8d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b116538485624e8d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b116538485624e8d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b116538485624e8d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b116538485624e8d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b116538485624e8d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b116538485624e8d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b116538485624e8d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b116538485624e8d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b116538485624e8d)]
    fn reference_b116538485624e8d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b116538485624e8d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9fb6ff261c7dd5b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9FB6FF261C7DD5B2,
        GROUP_NAME,
        "count_rust_arn_cloudtrail_d_12_9fb6ff261c7dd5b2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9fb6ff261c7dd5b2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9fb6ff261c7dd5b2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9fb6ff261c7dd5b2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9fb6ff261c7dd5b2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9fb6ff261c7dd5b2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9fb6ff261c7dd5b2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9fb6ff261c7dd5b2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9fb6ff261c7dd5b2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9fb6ff261c7dd5b2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9fb6ff261c7dd5b2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9fb6ff261c7dd5b2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9fb6ff261c7dd5b2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9fb6ff261c7dd5b2)]
    fn rust_9fb6ff261c7dd5b2(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9fb6ff261c7dd5b2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9fb6ff261c7dd5b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9FB6FF261C7DD5B2,
        GROUP_NAME,
        "count_rust_arn_cloudtrail_d_12_9fb6ff261c7dd5b2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9fb6ff261c7dd5b2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9fb6ff261c7dd5b2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9fb6ff261c7dd5b2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9fb6ff261c7dd5b2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9fb6ff261c7dd5b2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9fb6ff261c7dd5b2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9fb6ff261c7dd5b2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9fb6ff261c7dd5b2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9fb6ff261c7dd5b2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9fb6ff261c7dd5b2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9fb6ff261c7dd5b2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9fb6ff261c7dd5b2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9fb6ff261c7dd5b2)]
    fn reference_9fb6ff261c7dd5b2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9fb6ff261c7dd5b2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dac0ead9a6fce881(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DAC0EAD9A6FCE881,
        GROUP_NAME,
        "count_python_arch_s_ppc_w_dac0ead9a6fce881"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dac0ead9a6fce881)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dac0ead9a6fce881)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dac0ead9a6fce881)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dac0ead9a6fce881)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dac0ead9a6fce881)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dac0ead9a6fce881)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dac0ead9a6fce881)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dac0ead9a6fce881)]
    #[bench::space_run(args = (8usize), setup = setup_native_dac0ead9a6fce881)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dac0ead9a6fce881)]
    #[bench::alternating(args = (10usize), setup = setup_native_dac0ead9a6fce881)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dac0ead9a6fce881)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dac0ead9a6fce881)]
    fn native_dac0ead9a6fce881(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dac0ead9a6fce881"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dac0ead9a6fce881(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DAC0EAD9A6FCE881,
        GROUP_NAME,
        "count_rust_arch_s_ppc_w_dac0ead9a6fce881"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dac0ead9a6fce881)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dac0ead9a6fce881)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dac0ead9a6fce881)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dac0ead9a6fce881)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dac0ead9a6fce881)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dac0ead9a6fce881)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dac0ead9a6fce881)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dac0ead9a6fce881)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dac0ead9a6fce881)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dac0ead9a6fce881)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dac0ead9a6fce881)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dac0ead9a6fce881)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dac0ead9a6fce881)]
    fn rust_dac0ead9a6fce881(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dac0ead9a6fce881"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dac0ead9a6fce881(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DAC0EAD9A6FCE881,
        GROUP_NAME,
        "count_rust_arch_s_ppc_w_dac0ead9a6fce881"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dac0ead9a6fce881)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dac0ead9a6fce881)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dac0ead9a6fce881)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dac0ead9a6fce881)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dac0ead9a6fce881)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dac0ead9a6fce881)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dac0ead9a6fce881)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dac0ead9a6fce881)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dac0ead9a6fce881)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dac0ead9a6fce881)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dac0ead9a6fce881)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dac0ead9a6fce881)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dac0ead9a6fce881)]
    fn reference_dac0ead9a6fce881(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dac0ead9a6fce881"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_afcd849810192e1d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AFCD849810192E1D,
        GROUP_NAME,
        "count_rust_s_class_player_afcd849810192e1d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_afcd849810192e1d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_afcd849810192e1d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_afcd849810192e1d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_afcd849810192e1d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_afcd849810192e1d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_afcd849810192e1d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_afcd849810192e1d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_afcd849810192e1d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_afcd849810192e1d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_afcd849810192e1d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_afcd849810192e1d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_afcd849810192e1d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_afcd849810192e1d)]
    fn rust_afcd849810192e1d(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_afcd849810192e1d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_afcd849810192e1d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AFCD849810192E1D,
        GROUP_NAME,
        "count_rust_s_class_player_afcd849810192e1d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_afcd849810192e1d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_afcd849810192e1d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_afcd849810192e1d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_afcd849810192e1d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_afcd849810192e1d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_afcd849810192e1d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_afcd849810192e1d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_afcd849810192e1d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_afcd849810192e1d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_afcd849810192e1d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_afcd849810192e1d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_afcd849810192e1d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_afcd849810192e1d)]
    fn reference_afcd849810192e1d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_afcd849810192e1d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_40144093e3695701(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_40144093E3695701,
        GROUP_NAME,
        "count_rust_v1_runs_resume_40144093e3695701"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_40144093e3695701)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_40144093e3695701)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_40144093e3695701)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_40144093e3695701)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_40144093e3695701)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_40144093e3695701)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_40144093e3695701)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_40144093e3695701)]
    #[bench::space_run(args = (8usize), setup = setup_rust_40144093e3695701)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_40144093e3695701)]
    #[bench::alternating(args = (10usize), setup = setup_rust_40144093e3695701)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_40144093e3695701)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_40144093e3695701)]
    fn rust_40144093e3695701(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_40144093e3695701"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_40144093e3695701(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_40144093E3695701,
        GROUP_NAME,
        "count_rust_v1_runs_resume_40144093e3695701"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_40144093e3695701)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_40144093e3695701)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_40144093e3695701)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_40144093e3695701)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_40144093e3695701)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_40144093e3695701)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_40144093e3695701)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_40144093e3695701)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_40144093e3695701)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_40144093e3695701)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_40144093e3695701)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_40144093e3695701)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_40144093e3695701)]
    fn reference_40144093e3695701(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_40144093e3695701"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_057f914e7f8f8367(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_057F914E7F8F8367,
        GROUP_NAME,
        "count_rust_v1_threads_runs_stream_057f914e7f8f8367"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_057f914e7f8f8367)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_057f914e7f8f8367)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_057f914e7f8f8367)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_057f914e7f8f8367)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_057f914e7f8f8367)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_057f914e7f8f8367)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_057f914e7f8f8367)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_057f914e7f8f8367)]
    #[bench::space_run(args = (8usize), setup = setup_rust_057f914e7f8f8367)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_057f914e7f8f8367)]
    #[bench::alternating(args = (10usize), setup = setup_rust_057f914e7f8f8367)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_057f914e7f8f8367)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_057f914e7f8f8367)]
    fn rust_057f914e7f8f8367(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_057f914e7f8f8367"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_057f914e7f8f8367(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_057F914E7F8F8367,
        GROUP_NAME,
        "count_rust_v1_threads_runs_stream_057f914e7f8f8367"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_057f914e7f8f8367)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_057f914e7f8f8367)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_057f914e7f8f8367)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_057f914e7f8f8367)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_057f914e7f8f8367)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_057f914e7f8f8367)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_057f914e7f8f8367)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_057f914e7f8f8367)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_057f914e7f8f8367)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_057f914e7f8f8367)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_057f914e7f8f8367)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_057f914e7f8f8367)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_057f914e7f8f8367)]
    fn reference_057f914e7f8f8367(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_057f914e7f8f8367"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c87a275157e8c994(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C87A275157E8C994,
        GROUP_NAME,
        "count_python_x_custombc_createvideo_skipp_c87a275157e8c994"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c87a275157e8c994)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c87a275157e8c994)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c87a275157e8c994)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c87a275157e8c994)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c87a275157e8c994)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c87a275157e8c994)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c87a275157e8c994)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c87a275157e8c994)]
    #[bench::space_run(args = (8usize), setup = setup_native_c87a275157e8c994)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c87a275157e8c994)]
    #[bench::alternating(args = (10usize), setup = setup_native_c87a275157e8c994)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c87a275157e8c994)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c87a275157e8c994)]
    fn native_c87a275157e8c994(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c87a275157e8c994"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c87a275157e8c994(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C87A275157E8C994,
        GROUP_NAME,
        "count_rust_x_custombc_createvideo_skipp_c87a275157e8c994"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c87a275157e8c994)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c87a275157e8c994)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c87a275157e8c994)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c87a275157e8c994)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c87a275157e8c994)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c87a275157e8c994)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c87a275157e8c994)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c87a275157e8c994)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c87a275157e8c994)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c87a275157e8c994)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c87a275157e8c994)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c87a275157e8c994)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c87a275157e8c994)]
    fn rust_c87a275157e8c994(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c87a275157e8c994"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c87a275157e8c994(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C87A275157E8C994,
        GROUP_NAME,
        "count_rust_x_custombc_createvideo_skipp_c87a275157e8c994"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c87a275157e8c994)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c87a275157e8c994)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c87a275157e8c994)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c87a275157e8c994)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c87a275157e8c994)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c87a275157e8c994)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c87a275157e8c994)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c87a275157e8c994)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c87a275157e8c994)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c87a275157e8c994)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c87a275157e8c994)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c87a275157e8c994)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c87a275157e8c994)]
    fn reference_c87a275157e8c994(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c87a275157e8c994"
        );
        std::hint::black_box(result)
    }
    fn setup_native_794378d58d6db631(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_794378D58D6DB631,
        GROUP_NAME,
        "count_python_microsoft_d_d_d_794378d58d6db631"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_794378d58d6db631)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_794378d58d6db631)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_794378d58d6db631)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_794378d58d6db631)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_794378d58d6db631)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_794378d58d6db631)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_794378d58d6db631)]
    #[bench::zero_run(args = (7usize), setup = setup_native_794378d58d6db631)]
    #[bench::space_run(args = (8usize), setup = setup_native_794378d58d6db631)]
    #[bench::newline_run(args = (9usize), setup = setup_native_794378d58d6db631)]
    #[bench::alternating(args = (10usize), setup = setup_native_794378d58d6db631)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_794378d58d6db631)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_794378d58d6db631)]
    fn native_794378d58d6db631(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_794378d58d6db631"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_794378d58d6db631(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_794378D58D6DB631,
        GROUP_NAME,
        "count_rust_microsoft_d_d_d_794378d58d6db631"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_794378d58d6db631)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_794378d58d6db631)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_794378d58d6db631)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_794378d58d6db631)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_794378d58d6db631)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_794378d58d6db631)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_794378d58d6db631)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_794378d58d6db631)]
    #[bench::space_run(args = (8usize), setup = setup_rust_794378d58d6db631)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_794378d58d6db631)]
    #[bench::alternating(args = (10usize), setup = setup_rust_794378d58d6db631)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_794378d58d6db631)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_794378d58d6db631)]
    fn rust_794378d58d6db631(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_794378d58d6db631"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_794378d58d6db631(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_794378D58D6DB631,
        GROUP_NAME,
        "count_rust_microsoft_d_d_d_794378d58d6db631"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_794378d58d6db631)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_794378d58d6db631)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_794378d58d6db631)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_794378d58d6db631)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_794378d58d6db631)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_794378d58d6db631)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_794378d58d6db631)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_794378d58d6db631)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_794378d58d6db631)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_794378d58d6db631)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_794378d58d6db631)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_794378d58d6db631)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_794378d58d6db631)]
    fn reference_794378d58d6db631(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_794378d58d6db631"
        );
        std::hint::black_box(result)
    }
    fn setup_native_306fc9a0ab1fbe86(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_306FC9A0AB1FBE86,
        GROUP_NAME,
        "count_python_li_class_lecture_preview_306fc9a0ab1fbe86"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_306fc9a0ab1fbe86)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_306fc9a0ab1fbe86)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_306fc9a0ab1fbe86)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_306fc9a0ab1fbe86)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_306fc9a0ab1fbe86)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_306fc9a0ab1fbe86)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_306fc9a0ab1fbe86)]
    #[bench::zero_run(args = (7usize), setup = setup_native_306fc9a0ab1fbe86)]
    #[bench::space_run(args = (8usize), setup = setup_native_306fc9a0ab1fbe86)]
    #[bench::newline_run(args = (9usize), setup = setup_native_306fc9a0ab1fbe86)]
    #[bench::alternating(args = (10usize), setup = setup_native_306fc9a0ab1fbe86)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_306fc9a0ab1fbe86)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_306fc9a0ab1fbe86)]
    fn native_306fc9a0ab1fbe86(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_306fc9a0ab1fbe86"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_306fc9a0ab1fbe86(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_306FC9A0AB1FBE86,
        GROUP_NAME,
        "count_rust_li_class_lecture_preview_306fc9a0ab1fbe86"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_306fc9a0ab1fbe86)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_306fc9a0ab1fbe86)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_306fc9a0ab1fbe86)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_306fc9a0ab1fbe86)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_306fc9a0ab1fbe86)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_306fc9a0ab1fbe86)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_306fc9a0ab1fbe86)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_306fc9a0ab1fbe86)]
    #[bench::space_run(args = (8usize), setup = setup_rust_306fc9a0ab1fbe86)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_306fc9a0ab1fbe86)]
    #[bench::alternating(args = (10usize), setup = setup_rust_306fc9a0ab1fbe86)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_306fc9a0ab1fbe86)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_306fc9a0ab1fbe86)]
    fn rust_306fc9a0ab1fbe86(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_306fc9a0ab1fbe86"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_306fc9a0ab1fbe86(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_306FC9A0AB1FBE86,
        GROUP_NAME,
        "count_rust_li_class_lecture_preview_306fc9a0ab1fbe86"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_306fc9a0ab1fbe86)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_306fc9a0ab1fbe86)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_306fc9a0ab1fbe86)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_306fc9a0ab1fbe86)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_306fc9a0ab1fbe86)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_306fc9a0ab1fbe86)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_306fc9a0ab1fbe86)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_306fc9a0ab1fbe86)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_306fc9a0ab1fbe86)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_306fc9a0ab1fbe86)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_306fc9a0ab1fbe86)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_306fc9a0ab1fbe86)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_306fc9a0ab1fbe86)]
    fn reference_306fc9a0ab1fbe86(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_306fc9a0ab1fbe86"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bc50efa47dfcf24f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_BC50EFA47DFCF24F, GROUP_NAME, "count_rust_a_a_bc50efa47dfcf24f")]
    #[bench::empty(args = (0usize), setup = setup_rust_bc50efa47dfcf24f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bc50efa47dfcf24f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bc50efa47dfcf24f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bc50efa47dfcf24f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bc50efa47dfcf24f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bc50efa47dfcf24f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bc50efa47dfcf24f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bc50efa47dfcf24f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bc50efa47dfcf24f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bc50efa47dfcf24f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bc50efa47dfcf24f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bc50efa47dfcf24f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bc50efa47dfcf24f)]
    fn rust_bc50efa47dfcf24f(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bc50efa47dfcf24f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bc50efa47dfcf24f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BC50EFA47DFCF24F,
        GROUP_NAME,
        "count_rust_a_a_bc50efa47dfcf24f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bc50efa47dfcf24f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bc50efa47dfcf24f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bc50efa47dfcf24f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bc50efa47dfcf24f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bc50efa47dfcf24f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bc50efa47dfcf24f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bc50efa47dfcf24f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bc50efa47dfcf24f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bc50efa47dfcf24f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bc50efa47dfcf24f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bc50efa47dfcf24f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bc50efa47dfcf24f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bc50efa47dfcf24f)]
    fn reference_bc50efa47dfcf24f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bc50efa47dfcf24f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_385cdaac63bee477(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_385CDAAC63BEE477,
        GROUP_NAME,
        "count_rust_only_mkdocs_only_mkdocs_385cdaac63bee477"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_385cdaac63bee477)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_385cdaac63bee477)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_385cdaac63bee477)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_385cdaac63bee477)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_385cdaac63bee477)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_385cdaac63bee477)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_385cdaac63bee477)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_385cdaac63bee477)]
    #[bench::space_run(args = (8usize), setup = setup_rust_385cdaac63bee477)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_385cdaac63bee477)]
    #[bench::alternating(args = (10usize), setup = setup_rust_385cdaac63bee477)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_385cdaac63bee477)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_385cdaac63bee477)]
    fn rust_385cdaac63bee477(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_385cdaac63bee477"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_385cdaac63bee477(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_385CDAAC63BEE477,
        GROUP_NAME,
        "count_rust_only_mkdocs_only_mkdocs_385cdaac63bee477"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_385cdaac63bee477)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_385cdaac63bee477)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_385cdaac63bee477)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_385cdaac63bee477)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_385cdaac63bee477)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_385cdaac63bee477)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_385cdaac63bee477)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_385cdaac63bee477)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_385cdaac63bee477)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_385cdaac63bee477)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_385cdaac63bee477)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_385cdaac63bee477)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_385cdaac63bee477)]
    fn reference_385cdaac63bee477(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_385cdaac63bee477"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_41a78e62723acb5d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_41A78E62723ACB5D,
        GROUP_NAME,
        "count_rust_x01_x02_41a78e62723acb5d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_41a78e62723acb5d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_41a78e62723acb5d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_41a78e62723acb5d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_41a78e62723acb5d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_41a78e62723acb5d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_41a78e62723acb5d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_41a78e62723acb5d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_41a78e62723acb5d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_41a78e62723acb5d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_41a78e62723acb5d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_41a78e62723acb5d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_41a78e62723acb5d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_41a78e62723acb5d)]
    fn rust_41a78e62723acb5d(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_41a78e62723acb5d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_41a78e62723acb5d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_41A78E62723ACB5D,
        GROUP_NAME,
        "count_rust_x01_x02_41a78e62723acb5d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_41a78e62723acb5d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_41a78e62723acb5d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_41a78e62723acb5d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_41a78e62723acb5d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_41a78e62723acb5d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_41a78e62723acb5d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_41a78e62723acb5d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_41a78e62723acb5d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_41a78e62723acb5d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_41a78e62723acb5d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_41a78e62723acb5d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_41a78e62723acb5d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_41a78e62723acb5d)]
    fn reference_41a78e62723acb5d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_41a78e62723acb5d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8c333e341059530f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8C333E341059530F,
        GROUP_NAME,
        "count_rust_script_script_8c333e341059530f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8c333e341059530f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8c333e341059530f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8c333e341059530f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8c333e341059530f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8c333e341059530f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8c333e341059530f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8c333e341059530f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8c333e341059530f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8c333e341059530f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8c333e341059530f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8c333e341059530f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8c333e341059530f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8c333e341059530f)]
    fn rust_8c333e341059530f(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8c333e341059530f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8c333e341059530f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8C333E341059530F,
        GROUP_NAME,
        "count_rust_script_script_8c333e341059530f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8c333e341059530f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8c333e341059530f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8c333e341059530f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8c333e341059530f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8c333e341059530f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8c333e341059530f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8c333e341059530f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8c333e341059530f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8c333e341059530f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8c333e341059530f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8c333e341059530f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8c333e341059530f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8c333e341059530f)]
    fn reference_8c333e341059530f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8c333e341059530f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8f640fb468067bf2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8F640FB468067BF2, GROUP_NAME, "count_rust_href_8f640fb468067bf2")]
    #[bench::empty(args = (0usize), setup = setup_rust_8f640fb468067bf2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8f640fb468067bf2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8f640fb468067bf2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8f640fb468067bf2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8f640fb468067bf2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8f640fb468067bf2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8f640fb468067bf2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8f640fb468067bf2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8f640fb468067bf2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8f640fb468067bf2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8f640fb468067bf2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8f640fb468067bf2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8f640fb468067bf2)]
    fn rust_8f640fb468067bf2(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8f640fb468067bf2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8f640fb468067bf2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8F640FB468067BF2,
        GROUP_NAME,
        "count_rust_href_8f640fb468067bf2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8f640fb468067bf2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8f640fb468067bf2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8f640fb468067bf2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8f640fb468067bf2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8f640fb468067bf2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8f640fb468067bf2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8f640fb468067bf2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8f640fb468067bf2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8f640fb468067bf2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8f640fb468067bf2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8f640fb468067bf2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8f640fb468067bf2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8f640fb468067bf2)]
    fn reference_8f640fb468067bf2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8f640fb468067bf2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9e0ae93da42c3979(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9E0AE93DA42C3979,
        GROUP_NAME,
        "count_rust_style_style_9e0ae93da42c3979"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9e0ae93da42c3979)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9e0ae93da42c3979)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9e0ae93da42c3979)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9e0ae93da42c3979)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9e0ae93da42c3979)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9e0ae93da42c3979)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9e0ae93da42c3979)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9e0ae93da42c3979)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9e0ae93da42c3979)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9e0ae93da42c3979)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9e0ae93da42c3979)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9e0ae93da42c3979)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9e0ae93da42c3979)]
    fn rust_9e0ae93da42c3979(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9e0ae93da42c3979"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9e0ae93da42c3979(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9E0AE93DA42C3979,
        GROUP_NAME,
        "count_rust_style_style_9e0ae93da42c3979"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9e0ae93da42c3979)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9e0ae93da42c3979)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9e0ae93da42c3979)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9e0ae93da42c3979)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9e0ae93da42c3979)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9e0ae93da42c3979)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9e0ae93da42c3979)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9e0ae93da42c3979)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9e0ae93da42c3979)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9e0ae93da42c3979)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9e0ae93da42c3979)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9e0ae93da42c3979)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9e0ae93da42c3979)]
    fn reference_9e0ae93da42c3979(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9e0ae93da42c3979"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ad661b0f2b444f65(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_AD661B0F2B444F65, GROUP_NAME, "count_rust_xml_ad661b0f2b444f65")]
    #[bench::empty(args = (0usize), setup = setup_rust_ad661b0f2b444f65)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ad661b0f2b444f65)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ad661b0f2b444f65)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ad661b0f2b444f65)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ad661b0f2b444f65)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ad661b0f2b444f65)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ad661b0f2b444f65)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ad661b0f2b444f65)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ad661b0f2b444f65)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ad661b0f2b444f65)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ad661b0f2b444f65)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ad661b0f2b444f65)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ad661b0f2b444f65)]
    fn rust_ad661b0f2b444f65(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ad661b0f2b444f65"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ad661b0f2b444f65(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AD661B0F2B444F65,
        GROUP_NAME,
        "count_rust_xml_ad661b0f2b444f65"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ad661b0f2b444f65)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ad661b0f2b444f65)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ad661b0f2b444f65)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ad661b0f2b444f65)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ad661b0f2b444f65)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ad661b0f2b444f65)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ad661b0f2b444f65)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ad661b0f2b444f65)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ad661b0f2b444f65)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ad661b0f2b444f65)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ad661b0f2b444f65)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ad661b0f2b444f65)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ad661b0f2b444f65)]
    fn reference_ad661b0f2b444f65(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ad661b0f2b444f65"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e5133b4e3a9acfe3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E5133B4E3A9ACFE3,
        GROUP_NAME,
        "count_rust_tool_call_tool_call_e5133b4e3a9acfe3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e5133b4e3a9acfe3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e5133b4e3a9acfe3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e5133b4e3a9acfe3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e5133b4e3a9acfe3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e5133b4e3a9acfe3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e5133b4e3a9acfe3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e5133b4e3a9acfe3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e5133b4e3a9acfe3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e5133b4e3a9acfe3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e5133b4e3a9acfe3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e5133b4e3a9acfe3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e5133b4e3a9acfe3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e5133b4e3a9acfe3)]
    fn rust_e5133b4e3a9acfe3(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e5133b4e3a9acfe3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e5133b4e3a9acfe3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E5133B4E3A9ACFE3,
        GROUP_NAME,
        "count_rust_tool_call_tool_call_e5133b4e3a9acfe3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e5133b4e3a9acfe3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e5133b4e3a9acfe3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e5133b4e3a9acfe3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e5133b4e3a9acfe3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e5133b4e3a9acfe3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e5133b4e3a9acfe3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e5133b4e3a9acfe3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e5133b4e3a9acfe3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e5133b4e3a9acfe3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e5133b4e3a9acfe3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e5133b4e3a9acfe3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e5133b4e3a9acfe3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e5133b4e3a9acfe3)]
    fn reference_e5133b4e3a9acfe3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e5133b4e3a9acfe3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bb60895384e9c12f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BB60895384E9C12F,
        GROUP_NAME,
        "count_python_meta_charset_bb60895384e9c12f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bb60895384e9c12f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bb60895384e9c12f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bb60895384e9c12f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bb60895384e9c12f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bb60895384e9c12f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bb60895384e9c12f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bb60895384e9c12f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bb60895384e9c12f)]
    #[bench::space_run(args = (8usize), setup = setup_native_bb60895384e9c12f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bb60895384e9c12f)]
    #[bench::alternating(args = (10usize), setup = setup_native_bb60895384e9c12f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bb60895384e9c12f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bb60895384e9c12f)]
    fn native_bb60895384e9c12f(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bb60895384e9c12f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bb60895384e9c12f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BB60895384E9C12F,
        GROUP_NAME,
        "count_rust_meta_charset_bb60895384e9c12f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bb60895384e9c12f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bb60895384e9c12f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bb60895384e9c12f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bb60895384e9c12f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bb60895384e9c12f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bb60895384e9c12f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bb60895384e9c12f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bb60895384e9c12f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bb60895384e9c12f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bb60895384e9c12f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bb60895384e9c12f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bb60895384e9c12f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bb60895384e9c12f)]
    fn rust_bb60895384e9c12f(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bb60895384e9c12f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bb60895384e9c12f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BB60895384E9C12F,
        GROUP_NAME,
        "count_rust_meta_charset_bb60895384e9c12f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bb60895384e9c12f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bb60895384e9c12f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bb60895384e9c12f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bb60895384e9c12f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bb60895384e9c12f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bb60895384e9c12f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bb60895384e9c12f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bb60895384e9c12f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bb60895384e9c12f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bb60895384e9c12f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bb60895384e9c12f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bb60895384e9c12f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bb60895384e9c12f)]
    fn reference_bb60895384e9c12f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bb60895384e9c12f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_48d8528444263b1d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_48D8528444263B1D,
        GROUP_NAME,
        "count_rust_meta_content_charset_48d8528444263b1d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_48d8528444263b1d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_48d8528444263b1d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_48d8528444263b1d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_48d8528444263b1d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_48d8528444263b1d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_48d8528444263b1d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_48d8528444263b1d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_48d8528444263b1d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_48d8528444263b1d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_48d8528444263b1d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_48d8528444263b1d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_48d8528444263b1d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_48d8528444263b1d)]
    fn rust_48d8528444263b1d(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_48d8528444263b1d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_48d8528444263b1d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_48D8528444263B1D,
        GROUP_NAME,
        "count_rust_meta_content_charset_48d8528444263b1d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_48d8528444263b1d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_48d8528444263b1d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_48d8528444263b1d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_48d8528444263b1d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_48d8528444263b1d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_48d8528444263b1d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_48d8528444263b1d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_48d8528444263b1d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_48d8528444263b1d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_48d8528444263b1d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_48d8528444263b1d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_48d8528444263b1d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_48d8528444263b1d)]
    fn reference_48d8528444263b1d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_48d8528444263b1d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_29e29ca7d81f9c03(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_29E29CA7D81F9C03,
        GROUP_NAME,
        "count_python_memory_0_9_mb_29e29ca7d81f9c03"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_29e29ca7d81f9c03)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_29e29ca7d81f9c03)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_29e29ca7d81f9c03)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_29e29ca7d81f9c03)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_29e29ca7d81f9c03)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_29e29ca7d81f9c03)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_29e29ca7d81f9c03)]
    #[bench::zero_run(args = (7usize), setup = setup_native_29e29ca7d81f9c03)]
    #[bench::space_run(args = (8usize), setup = setup_native_29e29ca7d81f9c03)]
    #[bench::newline_run(args = (9usize), setup = setup_native_29e29ca7d81f9c03)]
    #[bench::alternating(args = (10usize), setup = setup_native_29e29ca7d81f9c03)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_29e29ca7d81f9c03)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_29e29ca7d81f9c03)]
    fn native_29e29ca7d81f9c03(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_29e29ca7d81f9c03"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_29e29ca7d81f9c03(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_29E29CA7D81F9C03,
        GROUP_NAME,
        "count_rust_memory_0_9_mb_29e29ca7d81f9c03"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_29e29ca7d81f9c03)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_29e29ca7d81f9c03)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_29e29ca7d81f9c03)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_29e29ca7d81f9c03)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_29e29ca7d81f9c03)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_29e29ca7d81f9c03)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_29e29ca7d81f9c03)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_29e29ca7d81f9c03)]
    #[bench::space_run(args = (8usize), setup = setup_rust_29e29ca7d81f9c03)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_29e29ca7d81f9c03)]
    #[bench::alternating(args = (10usize), setup = setup_rust_29e29ca7d81f9c03)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_29e29ca7d81f9c03)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_29e29ca7d81f9c03)]
    fn rust_29e29ca7d81f9c03(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_29e29ca7d81f9c03"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_29e29ca7d81f9c03(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_29E29CA7D81F9C03,
        GROUP_NAME,
        "count_rust_memory_0_9_mb_29e29ca7d81f9c03"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_29e29ca7d81f9c03)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_29e29ca7d81f9c03)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_29e29ca7d81f9c03)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_29e29ca7d81f9c03)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_29e29ca7d81f9c03)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_29e29ca7d81f9c03)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_29e29ca7d81f9c03)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_29e29ca7d81f9c03)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_29e29ca7d81f9c03)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_29e29ca7d81f9c03)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_29e29ca7d81f9c03)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_29e29ca7d81f9c03)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_29e29ca7d81f9c03)]
    fn reference_29e29ca7d81f9c03(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_29e29ca7d81f9c03"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c198f8f832c8d4d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C198F8F832C8D4D1,
        GROUP_NAME,
        "count_python_0_0_9_oe_c198f8f832c8d4d1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c198f8f832c8d4d1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c198f8f832c8d4d1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c198f8f832c8d4d1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c198f8f832c8d4d1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c198f8f832c8d4d1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c198f8f832c8d4d1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c198f8f832c8d4d1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c198f8f832c8d4d1)]
    #[bench::space_run(args = (8usize), setup = setup_native_c198f8f832c8d4d1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c198f8f832c8d4d1)]
    #[bench::alternating(args = (10usize), setup = setup_native_c198f8f832c8d4d1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c198f8f832c8d4d1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c198f8f832c8d4d1)]
    fn native_c198f8f832c8d4d1(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c198f8f832c8d4d1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c198f8f832c8d4d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C198F8F832C8D4D1,
        GROUP_NAME,
        "count_rust_0_0_9_oe_c198f8f832c8d4d1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c198f8f832c8d4d1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c198f8f832c8d4d1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c198f8f832c8d4d1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c198f8f832c8d4d1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c198f8f832c8d4d1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c198f8f832c8d4d1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c198f8f832c8d4d1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c198f8f832c8d4d1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c198f8f832c8d4d1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c198f8f832c8d4d1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c198f8f832c8d4d1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c198f8f832c8d4d1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c198f8f832c8d4d1)]
    fn rust_c198f8f832c8d4d1(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c198f8f832c8d4d1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c198f8f832c8d4d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C198F8F832C8D4D1,
        GROUP_NAME,
        "count_rust_0_0_9_oe_c198f8f832c8d4d1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c198f8f832c8d4d1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c198f8f832c8d4d1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c198f8f832c8d4d1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c198f8f832c8d4d1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c198f8f832c8d4d1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c198f8f832c8d4d1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c198f8f832c8d4d1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c198f8f832c8d4d1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c198f8f832c8d4d1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c198f8f832c8d4d1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c198f8f832c8d4d1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c198f8f832c8d4d1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c198f8f832c8d4d1)]
    fn reference_c198f8f832c8d4d1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c198f8f832c8d4d1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_56e60612edb5c212(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_56E60612EDB5C212,
        GROUP_NAME,
        "count_python_t_s_if_we_56e60612edb5c212"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_56e60612edb5c212)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_56e60612edb5c212)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_56e60612edb5c212)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_56e60612edb5c212)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_56e60612edb5c212)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_56e60612edb5c212)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_56e60612edb5c212)]
    #[bench::zero_run(args = (7usize), setup = setup_native_56e60612edb5c212)]
    #[bench::space_run(args = (8usize), setup = setup_native_56e60612edb5c212)]
    #[bench::newline_run(args = (9usize), setup = setup_native_56e60612edb5c212)]
    #[bench::alternating(args = (10usize), setup = setup_native_56e60612edb5c212)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_56e60612edb5c212)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_56e60612edb5c212)]
    fn native_56e60612edb5c212(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_56e60612edb5c212"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_56e60612edb5c212(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_56E60612EDB5C212,
        GROUP_NAME,
        "count_rust_t_s_if_we_56e60612edb5c212"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_56e60612edb5c212)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_56e60612edb5c212)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_56e60612edb5c212)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_56e60612edb5c212)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_56e60612edb5c212)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_56e60612edb5c212)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_56e60612edb5c212)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_56e60612edb5c212)]
    #[bench::space_run(args = (8usize), setup = setup_rust_56e60612edb5c212)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_56e60612edb5c212)]
    #[bench::alternating(args = (10usize), setup = setup_rust_56e60612edb5c212)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_56e60612edb5c212)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_56e60612edb5c212)]
    fn rust_56e60612edb5c212(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_56e60612edb5c212"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_56e60612edb5c212(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_56E60612EDB5C212,
        GROUP_NAME,
        "count_rust_t_s_if_we_56e60612edb5c212"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_56e60612edb5c212)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_56e60612edb5c212)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_56e60612edb5c212)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_56e60612edb5c212)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_56e60612edb5c212)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_56e60612edb5c212)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_56e60612edb5c212)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_56e60612edb5c212)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_56e60612edb5c212)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_56e60612edb5c212)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_56e60612edb5c212)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_56e60612edb5c212)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_56e60612edb5c212)]
    fn reference_56e60612edb5c212(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_56e60612edb5c212"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3ca91abd34b69f3e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3CA91ABD34B69F3E,
        GROUP_NAME,
        "count_python_s_s_3ca91abd34b69f3e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3ca91abd34b69f3e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3ca91abd34b69f3e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3ca91abd34b69f3e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3ca91abd34b69f3e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3ca91abd34b69f3e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3ca91abd34b69f3e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3ca91abd34b69f3e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3ca91abd34b69f3e)]
    #[bench::space_run(args = (8usize), setup = setup_native_3ca91abd34b69f3e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3ca91abd34b69f3e)]
    #[bench::alternating(args = (10usize), setup = setup_native_3ca91abd34b69f3e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3ca91abd34b69f3e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3ca91abd34b69f3e)]
    fn native_3ca91abd34b69f3e(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3ca91abd34b69f3e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3ca91abd34b69f3e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3CA91ABD34B69F3E, GROUP_NAME, "count_rust_s_s_3ca91abd34b69f3e")]
    #[bench::empty(args = (0usize), setup = setup_rust_3ca91abd34b69f3e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3ca91abd34b69f3e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3ca91abd34b69f3e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3ca91abd34b69f3e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3ca91abd34b69f3e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3ca91abd34b69f3e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3ca91abd34b69f3e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3ca91abd34b69f3e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3ca91abd34b69f3e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3ca91abd34b69f3e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3ca91abd34b69f3e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3ca91abd34b69f3e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3ca91abd34b69f3e)]
    fn rust_3ca91abd34b69f3e(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3ca91abd34b69f3e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3ca91abd34b69f3e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3CA91ABD34B69F3E,
        GROUP_NAME,
        "count_rust_s_s_3ca91abd34b69f3e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3ca91abd34b69f3e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3ca91abd34b69f3e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3ca91abd34b69f3e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3ca91abd34b69f3e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3ca91abd34b69f3e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3ca91abd34b69f3e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3ca91abd34b69f3e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3ca91abd34b69f3e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3ca91abd34b69f3e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3ca91abd34b69f3e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3ca91abd34b69f3e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3ca91abd34b69f3e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3ca91abd34b69f3e)]
    fn reference_3ca91abd34b69f3e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3ca91abd34b69f3e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6afad111c9362637(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6AFAD111C9362637,
        GROUP_NAME,
        "count_python_s_a_za_z_6afad111c9362637"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6afad111c9362637)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6afad111c9362637)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6afad111c9362637)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6afad111c9362637)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6afad111c9362637)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6afad111c9362637)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6afad111c9362637)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6afad111c9362637)]
    #[bench::space_run(args = (8usize), setup = setup_native_6afad111c9362637)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6afad111c9362637)]
    #[bench::alternating(args = (10usize), setup = setup_native_6afad111c9362637)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6afad111c9362637)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6afad111c9362637)]
    fn native_6afad111c9362637(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6afad111c9362637"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6afad111c9362637(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6AFAD111C9362637,
        GROUP_NAME,
        "count_rust_s_a_za_z_6afad111c9362637"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6afad111c9362637)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6afad111c9362637)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6afad111c9362637)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6afad111c9362637)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6afad111c9362637)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6afad111c9362637)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6afad111c9362637)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6afad111c9362637)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6afad111c9362637)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6afad111c9362637)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6afad111c9362637)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6afad111c9362637)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6afad111c9362637)]
    fn rust_6afad111c9362637(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6afad111c9362637"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6afad111c9362637(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6AFAD111C9362637,
        GROUP_NAME,
        "count_rust_s_a_za_z_6afad111c9362637"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6afad111c9362637)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6afad111c9362637)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6afad111c9362637)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6afad111c9362637)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6afad111c9362637)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6afad111c9362637)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6afad111c9362637)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6afad111c9362637)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6afad111c9362637)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6afad111c9362637)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6afad111c9362637)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6afad111c9362637)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6afad111c9362637)]
    fn reference_6afad111c9362637(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6afad111c9362637"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c06354c00e8583d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C06354C00E8583D2,
        GROUP_NAME,
        "count_python_s_w_w_d_c06354c00e8583d2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c06354c00e8583d2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c06354c00e8583d2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c06354c00e8583d2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c06354c00e8583d2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c06354c00e8583d2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c06354c00e8583d2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c06354c00e8583d2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c06354c00e8583d2)]
    #[bench::space_run(args = (8usize), setup = setup_native_c06354c00e8583d2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c06354c00e8583d2)]
    #[bench::alternating(args = (10usize), setup = setup_native_c06354c00e8583d2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c06354c00e8583d2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c06354c00e8583d2)]
    fn native_c06354c00e8583d2(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c06354c00e8583d2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c06354c00e8583d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C06354C00E8583D2,
        GROUP_NAME,
        "count_rust_s_w_w_d_c06354c00e8583d2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c06354c00e8583d2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c06354c00e8583d2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c06354c00e8583d2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c06354c00e8583d2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c06354c00e8583d2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c06354c00e8583d2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c06354c00e8583d2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c06354c00e8583d2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c06354c00e8583d2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c06354c00e8583d2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c06354c00e8583d2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c06354c00e8583d2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c06354c00e8583d2)]
    fn rust_c06354c00e8583d2(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c06354c00e8583d2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c06354c00e8583d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C06354C00E8583D2,
        GROUP_NAME,
        "count_rust_s_w_w_d_c06354c00e8583d2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c06354c00e8583d2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c06354c00e8583d2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c06354c00e8583d2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c06354c00e8583d2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c06354c00e8583d2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c06354c00e8583d2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c06354c00e8583d2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c06354c00e8583d2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c06354c00e8583d2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c06354c00e8583d2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c06354c00e8583d2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c06354c00e8583d2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c06354c00e8583d2)]
    fn reference_c06354c00e8583d2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c06354c00e8583d2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ef7267d907b4ec71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EF7267D907B4EC71,
        GROUP_NAME,
        "count_python_s_w_w_d_ef7267d907b4ec71"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ef7267d907b4ec71)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ef7267d907b4ec71)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ef7267d907b4ec71)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ef7267d907b4ec71)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ef7267d907b4ec71)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ef7267d907b4ec71)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ef7267d907b4ec71)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ef7267d907b4ec71)]
    #[bench::space_run(args = (8usize), setup = setup_native_ef7267d907b4ec71)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ef7267d907b4ec71)]
    #[bench::alternating(args = (10usize), setup = setup_native_ef7267d907b4ec71)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ef7267d907b4ec71)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ef7267d907b4ec71)]
    fn native_ef7267d907b4ec71(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ef7267d907b4ec71"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ef7267d907b4ec71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EF7267D907B4EC71,
        GROUP_NAME,
        "count_rust_s_w_w_d_ef7267d907b4ec71"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ef7267d907b4ec71)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ef7267d907b4ec71)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ef7267d907b4ec71)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ef7267d907b4ec71)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ef7267d907b4ec71)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ef7267d907b4ec71)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ef7267d907b4ec71)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ef7267d907b4ec71)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ef7267d907b4ec71)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ef7267d907b4ec71)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ef7267d907b4ec71)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ef7267d907b4ec71)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ef7267d907b4ec71)]
    fn rust_ef7267d907b4ec71(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ef7267d907b4ec71"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ef7267d907b4ec71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EF7267D907B4EC71,
        GROUP_NAME,
        "count_rust_s_w_w_d_ef7267d907b4ec71"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ef7267d907b4ec71)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ef7267d907b4ec71)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ef7267d907b4ec71)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ef7267d907b4ec71)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ef7267d907b4ec71)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ef7267d907b4ec71)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ef7267d907b4ec71)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ef7267d907b4ec71)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ef7267d907b4ec71)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ef7267d907b4ec71)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ef7267d907b4ec71)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ef7267d907b4ec71)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ef7267d907b4ec71)]
    fn reference_ef7267d907b4ec71(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ef7267d907b4ec71"
        );
        std::hint::black_box(result)
    }
    fn setup_native_938aaeeec8f11cb5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_938AAEEEC8F11CB5,
        GROUP_NAME,
        "count_python_s_s_938aaeeec8f11cb5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_938aaeeec8f11cb5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_938aaeeec8f11cb5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_938aaeeec8f11cb5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_938aaeeec8f11cb5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_938aaeeec8f11cb5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_938aaeeec8f11cb5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_938aaeeec8f11cb5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_938aaeeec8f11cb5)]
    #[bench::space_run(args = (8usize), setup = setup_native_938aaeeec8f11cb5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_938aaeeec8f11cb5)]
    #[bench::alternating(args = (10usize), setup = setup_native_938aaeeec8f11cb5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_938aaeeec8f11cb5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_938aaeeec8f11cb5)]
    fn native_938aaeeec8f11cb5(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_938aaeeec8f11cb5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_938aaeeec8f11cb5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_938AAEEEC8F11CB5, GROUP_NAME, "count_rust_s_s_938aaeeec8f11cb5")]
    #[bench::empty(args = (0usize), setup = setup_rust_938aaeeec8f11cb5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_938aaeeec8f11cb5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_938aaeeec8f11cb5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_938aaeeec8f11cb5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_938aaeeec8f11cb5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_938aaeeec8f11cb5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_938aaeeec8f11cb5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_938aaeeec8f11cb5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_938aaeeec8f11cb5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_938aaeeec8f11cb5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_938aaeeec8f11cb5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_938aaeeec8f11cb5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_938aaeeec8f11cb5)]
    fn rust_938aaeeec8f11cb5(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_938aaeeec8f11cb5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_938aaeeec8f11cb5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_938AAEEEC8F11CB5,
        GROUP_NAME,
        "count_rust_s_s_938aaeeec8f11cb5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_938aaeeec8f11cb5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_938aaeeec8f11cb5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_938aaeeec8f11cb5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_938aaeeec8f11cb5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_938aaeeec8f11cb5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_938aaeeec8f11cb5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_938aaeeec8f11cb5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_938aaeeec8f11cb5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_938aaeeec8f11cb5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_938aaeeec8f11cb5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_938aaeeec8f11cb5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_938aaeeec8f11cb5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_938aaeeec8f11cb5)]
    fn reference_938aaeeec8f11cb5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_938aaeeec8f11cb5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_faa00320cd818a3b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FAA00320CD818A3B,
        GROUP_NAME,
        "count_python_agent_s_a_z0_faa00320cd818a3b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_faa00320cd818a3b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_faa00320cd818a3b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_faa00320cd818a3b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_faa00320cd818a3b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_faa00320cd818a3b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_faa00320cd818a3b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_faa00320cd818a3b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_faa00320cd818a3b)]
    #[bench::space_run(args = (8usize), setup = setup_native_faa00320cd818a3b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_faa00320cd818a3b)]
    #[bench::alternating(args = (10usize), setup = setup_native_faa00320cd818a3b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_faa00320cd818a3b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_faa00320cd818a3b)]
    fn native_faa00320cd818a3b(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_faa00320cd818a3b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_faa00320cd818a3b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FAA00320CD818A3B,
        GROUP_NAME,
        "count_rust_agent_s_a_z0_faa00320cd818a3b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_faa00320cd818a3b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_faa00320cd818a3b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_faa00320cd818a3b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_faa00320cd818a3b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_faa00320cd818a3b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_faa00320cd818a3b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_faa00320cd818a3b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_faa00320cd818a3b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_faa00320cd818a3b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_faa00320cd818a3b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_faa00320cd818a3b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_faa00320cd818a3b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_faa00320cd818a3b)]
    fn rust_faa00320cd818a3b(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_faa00320cd818a3b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_faa00320cd818a3b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FAA00320CD818A3B,
        GROUP_NAME,
        "count_rust_agent_s_a_z0_faa00320cd818a3b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_faa00320cd818a3b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_faa00320cd818a3b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_faa00320cd818a3b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_faa00320cd818a3b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_faa00320cd818a3b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_faa00320cd818a3b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_faa00320cd818a3b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_faa00320cd818a3b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_faa00320cd818a3b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_faa00320cd818a3b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_faa00320cd818a3b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_faa00320cd818a3b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_faa00320cd818a3b)]
    fn reference_faa00320cd818a3b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_faa00320cd818a3b"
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
                criterion::BenchmarkId::new(NATIVE_214E5CE84DFFE760.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_214e5ce84dffe760(regime);
                    bencher.iter(|| native_214e5ce84dffe760(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_214E5CE84DFFE760.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_214e5ce84dffe760(regime);
                    bencher.iter(|| rust_214e5ce84dffe760(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_214E5CE84DFFE760.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_214e5ce84dffe760(regime);
                    bencher.iter(|| reference_214e5ce84dffe760(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9671E8CF8F3B2375.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9671e8cf8f3b2375(regime);
                    bencher.iter(|| native_9671e8cf8f3b2375(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9671E8CF8F3B2375.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9671e8cf8f3b2375(regime);
                    bencher.iter(|| rust_9671e8cf8f3b2375(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9671E8CF8F3B2375.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9671e8cf8f3b2375(regime);
                    bencher.iter(|| reference_9671e8cf8f3b2375(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A09E4BFFF5AD8998.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a09e4bfff5ad8998(regime);
                    bencher.iter(|| native_a09e4bfff5ad8998(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A09E4BFFF5AD8998.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a09e4bfff5ad8998(regime);
                    bencher.iter(|| rust_a09e4bfff5ad8998(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A09E4BFFF5AD8998.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a09e4bfff5ad8998(regime);
                    bencher.iter(|| reference_a09e4bfff5ad8998(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1A3857761B198923.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1a3857761b198923(regime);
                    bencher.iter(|| rust_1a3857761b198923(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1A3857761B198923.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1a3857761b198923(regime);
                    bencher.iter(|| reference_1a3857761b198923(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B116538485624E8D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b116538485624e8d(regime);
                    bencher.iter(|| rust_b116538485624e8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B116538485624E8D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b116538485624e8d(regime);
                    bencher.iter(|| reference_b116538485624e8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9FB6FF261C7DD5B2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9fb6ff261c7dd5b2(regime);
                    bencher.iter(|| rust_9fb6ff261c7dd5b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9FB6FF261C7DD5B2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9fb6ff261c7dd5b2(regime);
                    bencher.iter(|| reference_9fb6ff261c7dd5b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DAC0EAD9A6FCE881.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dac0ead9a6fce881(regime);
                    bencher.iter(|| native_dac0ead9a6fce881(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DAC0EAD9A6FCE881.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dac0ead9a6fce881(regime);
                    bencher.iter(|| rust_dac0ead9a6fce881(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DAC0EAD9A6FCE881.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dac0ead9a6fce881(regime);
                    bencher.iter(|| reference_dac0ead9a6fce881(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AFCD849810192E1D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_afcd849810192e1d(regime);
                    bencher.iter(|| rust_afcd849810192e1d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AFCD849810192E1D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_afcd849810192e1d(regime);
                    bencher.iter(|| reference_afcd849810192e1d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_40144093E3695701.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_40144093e3695701(regime);
                    bencher.iter(|| rust_40144093e3695701(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_40144093E3695701.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_40144093e3695701(regime);
                    bencher.iter(|| reference_40144093e3695701(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_057F914E7F8F8367.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_057f914e7f8f8367(regime);
                    bencher.iter(|| rust_057f914e7f8f8367(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_057F914E7F8F8367.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_057f914e7f8f8367(regime);
                    bencher.iter(|| reference_057f914e7f8f8367(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C87A275157E8C994.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c87a275157e8c994(regime);
                    bencher.iter(|| native_c87a275157e8c994(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C87A275157E8C994.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c87a275157e8c994(regime);
                    bencher.iter(|| rust_c87a275157e8c994(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C87A275157E8C994.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c87a275157e8c994(regime);
                    bencher.iter(|| reference_c87a275157e8c994(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_794378D58D6DB631.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_794378d58d6db631(regime);
                    bencher.iter(|| native_794378d58d6db631(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_794378D58D6DB631.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_794378d58d6db631(regime);
                    bencher.iter(|| rust_794378d58d6db631(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_794378D58D6DB631.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_794378d58d6db631(regime);
                    bencher.iter(|| reference_794378d58d6db631(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_306FC9A0AB1FBE86.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_306fc9a0ab1fbe86(regime);
                    bencher.iter(|| native_306fc9a0ab1fbe86(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_306FC9A0AB1FBE86.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_306fc9a0ab1fbe86(regime);
                    bencher.iter(|| rust_306fc9a0ab1fbe86(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_306FC9A0AB1FBE86.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_306fc9a0ab1fbe86(regime);
                    bencher.iter(|| reference_306fc9a0ab1fbe86(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BC50EFA47DFCF24F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bc50efa47dfcf24f(regime);
                    bencher.iter(|| rust_bc50efa47dfcf24f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BC50EFA47DFCF24F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bc50efa47dfcf24f(regime);
                    bencher.iter(|| reference_bc50efa47dfcf24f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_385CDAAC63BEE477.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_385cdaac63bee477(regime);
                    bencher.iter(|| rust_385cdaac63bee477(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_385CDAAC63BEE477.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_385cdaac63bee477(regime);
                    bencher.iter(|| reference_385cdaac63bee477(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_41A78E62723ACB5D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_41a78e62723acb5d(regime);
                    bencher.iter(|| rust_41a78e62723acb5d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_41A78E62723ACB5D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_41a78e62723acb5d(regime);
                    bencher.iter(|| reference_41a78e62723acb5d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8C333E341059530F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8c333e341059530f(regime);
                    bencher.iter(|| rust_8c333e341059530f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8C333E341059530F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8c333e341059530f(regime);
                    bencher.iter(|| reference_8c333e341059530f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8F640FB468067BF2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8f640fb468067bf2(regime);
                    bencher.iter(|| rust_8f640fb468067bf2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8F640FB468067BF2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8f640fb468067bf2(regime);
                    bencher.iter(|| reference_8f640fb468067bf2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9E0AE93DA42C3979.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9e0ae93da42c3979(regime);
                    bencher.iter(|| rust_9e0ae93da42c3979(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9E0AE93DA42C3979.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9e0ae93da42c3979(regime);
                    bencher.iter(|| reference_9e0ae93da42c3979(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AD661B0F2B444F65.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ad661b0f2b444f65(regime);
                    bencher.iter(|| rust_ad661b0f2b444f65(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AD661B0F2B444F65.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ad661b0f2b444f65(regime);
                    bencher.iter(|| reference_ad661b0f2b444f65(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E5133B4E3A9ACFE3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e5133b4e3a9acfe3(regime);
                    bencher.iter(|| rust_e5133b4e3a9acfe3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E5133B4E3A9ACFE3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e5133b4e3a9acfe3(regime);
                    bencher.iter(|| reference_e5133b4e3a9acfe3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BB60895384E9C12F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bb60895384e9c12f(regime);
                    bencher.iter(|| native_bb60895384e9c12f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BB60895384E9C12F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bb60895384e9c12f(regime);
                    bencher.iter(|| rust_bb60895384e9c12f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BB60895384E9C12F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bb60895384e9c12f(regime);
                    bencher.iter(|| reference_bb60895384e9c12f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_48D8528444263B1D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_48d8528444263b1d(regime);
                    bencher.iter(|| rust_48d8528444263b1d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_48D8528444263B1D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_48d8528444263b1d(regime);
                    bencher.iter(|| reference_48d8528444263b1d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_29E29CA7D81F9C03.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_29e29ca7d81f9c03(regime);
                    bencher.iter(|| native_29e29ca7d81f9c03(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_29E29CA7D81F9C03.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_29e29ca7d81f9c03(regime);
                    bencher.iter(|| rust_29e29ca7d81f9c03(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_29E29CA7D81F9C03.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_29e29ca7d81f9c03(regime);
                    bencher.iter(|| reference_29e29ca7d81f9c03(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C198F8F832C8D4D1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c198f8f832c8d4d1(regime);
                    bencher.iter(|| native_c198f8f832c8d4d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C198F8F832C8D4D1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c198f8f832c8d4d1(regime);
                    bencher.iter(|| rust_c198f8f832c8d4d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C198F8F832C8D4D1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c198f8f832c8d4d1(regime);
                    bencher.iter(|| reference_c198f8f832c8d4d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_56E60612EDB5C212.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_56e60612edb5c212(regime);
                    bencher.iter(|| native_56e60612edb5c212(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_56E60612EDB5C212.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_56e60612edb5c212(regime);
                    bencher.iter(|| rust_56e60612edb5c212(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_56E60612EDB5C212.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_56e60612edb5c212(regime);
                    bencher.iter(|| reference_56e60612edb5c212(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3CA91ABD34B69F3E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3ca91abd34b69f3e(regime);
                    bencher.iter(|| native_3ca91abd34b69f3e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3CA91ABD34B69F3E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3ca91abd34b69f3e(regime);
                    bencher.iter(|| rust_3ca91abd34b69f3e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3CA91ABD34B69F3E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3ca91abd34b69f3e(regime);
                    bencher.iter(|| reference_3ca91abd34b69f3e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6AFAD111C9362637.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6afad111c9362637(regime);
                    bencher.iter(|| native_6afad111c9362637(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6AFAD111C9362637.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6afad111c9362637(regime);
                    bencher.iter(|| rust_6afad111c9362637(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6AFAD111C9362637.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6afad111c9362637(regime);
                    bencher.iter(|| reference_6afad111c9362637(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C06354C00E8583D2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c06354c00e8583d2(regime);
                    bencher.iter(|| native_c06354c00e8583d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C06354C00E8583D2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c06354c00e8583d2(regime);
                    bencher.iter(|| rust_c06354c00e8583d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C06354C00E8583D2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c06354c00e8583d2(regime);
                    bencher.iter(|| reference_c06354c00e8583d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EF7267D907B4EC71.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ef7267d907b4ec71(regime);
                    bencher.iter(|| native_ef7267d907b4ec71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EF7267D907B4EC71.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ef7267d907b4ec71(regime);
                    bencher.iter(|| rust_ef7267d907b4ec71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EF7267D907B4EC71.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ef7267d907b4ec71(regime);
                    bencher.iter(|| reference_ef7267d907b4ec71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_938AAEEEC8F11CB5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_938aaeeec8f11cb5(regime);
                    bencher.iter(|| native_938aaeeec8f11cb5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_938AAEEEC8F11CB5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_938aaeeec8f11cb5(regime);
                    bencher.iter(|| rust_938aaeeec8f11cb5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_938AAEEEC8F11CB5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_938aaeeec8f11cb5(regime);
                    bencher.iter(|| reference_938aaeeec8f11cb5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FAA00320CD818A3B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_faa00320cd818a3b(regime);
                    bencher.iter(|| native_faa00320cd818a3b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FAA00320CD818A3B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_faa00320cd818a3b(regime);
                    bencher.iter(|| rust_faa00320cd818a3b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FAA00320CD818A3B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_faa00320cd818a3b(regime);
                    bencher.iter(|| reference_faa00320cd818a3b(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_214E5CE84DFFE760 , RUST_214E5CE84DFFE760 , REFERENCE_214E5CE84DFFE760 , NATIVE_9671E8CF8F3B2375 , RUST_9671E8CF8F3B2375 , REFERENCE_9671E8CF8F3B2375 , NATIVE_A09E4BFFF5AD8998 , RUST_A09E4BFFF5AD8998 , REFERENCE_A09E4BFFF5AD8998 , RUST_1A3857761B198923 , REFERENCE_1A3857761B198923 , RUST_B116538485624E8D , REFERENCE_B116538485624E8D , RUST_9FB6FF261C7DD5B2 , REFERENCE_9FB6FF261C7DD5B2 , NATIVE_DAC0EAD9A6FCE881 , RUST_DAC0EAD9A6FCE881 , REFERENCE_DAC0EAD9A6FCE881 , RUST_AFCD849810192E1D , REFERENCE_AFCD849810192E1D , RUST_40144093E3695701 , REFERENCE_40144093E3695701 , RUST_057F914E7F8F8367 , REFERENCE_057F914E7F8F8367 , NATIVE_C87A275157E8C994 , RUST_C87A275157E8C994 , REFERENCE_C87A275157E8C994 , NATIVE_794378D58D6DB631 , RUST_794378D58D6DB631 , REFERENCE_794378D58D6DB631 , NATIVE_306FC9A0AB1FBE86 , RUST_306FC9A0AB1FBE86 , REFERENCE_306FC9A0AB1FBE86 , RUST_BC50EFA47DFCF24F , REFERENCE_BC50EFA47DFCF24F , RUST_385CDAAC63BEE477 , REFERENCE_385CDAAC63BEE477 , RUST_41A78E62723ACB5D , REFERENCE_41A78E62723ACB5D , RUST_8C333E341059530F , REFERENCE_8C333E341059530F , RUST_8F640FB468067BF2 , REFERENCE_8F640FB468067BF2 , RUST_9E0AE93DA42C3979 , REFERENCE_9E0AE93DA42C3979 , RUST_AD661B0F2B444F65 , REFERENCE_AD661B0F2B444F65 , RUST_E5133B4E3A9ACFE3 , REFERENCE_E5133B4E3A9ACFE3 , NATIVE_BB60895384E9C12F , RUST_BB60895384E9C12F , REFERENCE_BB60895384E9C12F , RUST_48D8528444263B1D , REFERENCE_48D8528444263B1D , NATIVE_29E29CA7D81F9C03 , RUST_29E29CA7D81F9C03 , REFERENCE_29E29CA7D81F9C03 , NATIVE_C198F8F832C8D4D1 , RUST_C198F8F832C8D4D1 , REFERENCE_C198F8F832C8D4D1 , NATIVE_56E60612EDB5C212 , RUST_56E60612EDB5C212 , REFERENCE_56E60612EDB5C212 , NATIVE_3CA91ABD34B69F3E , RUST_3CA91ABD34B69F3E , REFERENCE_3CA91ABD34B69F3E , NATIVE_6AFAD111C9362637 , RUST_6AFAD111C9362637 , REFERENCE_6AFAD111C9362637 , NATIVE_C06354C00E8583D2 , RUST_C06354C00E8583D2 , REFERENCE_C06354C00E8583D2 , NATIVE_EF7267D907B4EC71 , RUST_EF7267D907B4EC71 , REFERENCE_EF7267D907B4EC71 , NATIVE_938AAEEEC8F11CB5 , RUST_938AAEEEC8F11CB5 , REFERENCE_938AAEEEC8F11CB5 , NATIVE_FAA00320CD818A3B , RUST_FAA00320CD818A3B , REFERENCE_FAA00320CD818A3B] , } , } ,);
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
