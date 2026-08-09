//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_repeat_unicode_011";
regexity::regex!(
    Native0,
    "\\\\textbf\\{Access tier\\.\\}\\s*(\\w+)",
    dialect = Python
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "\\\\textbf\\{Access tier\\.\\}\\s*(\\w+)",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "nplurals=\\s*(\\d+)", dialect = Python);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "nplurals=\\s*(\\d+)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "<=\\s*(\\d+)", dialect = Python);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "<=\\s*(\\d+)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "-isysroot\\s*(\\S+)", dialect = Python);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "-isysroot\\s*(\\S+)", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    ">\\s*([^<>:]{2,30}):\\s*<[^>]*>\\s*([^<>]{1,50}?)\\s*<",
    dialect = Python
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    ">\\s*([^<>:]{2,30}):\\s*<[^>]*>\\s*([^<>]{1,50}?)\\s*<",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "```json\\s*(.*?)\\s*```", dialect = Python);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "```json\\s*(.*?)\\s*```", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "#\\s*(\\w*)\\s*=([^#]*)#", dialect = Python);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "#\\s*(\\w*)\\s*=([^#]*)#", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "memory_attention.*", dialect = Python);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "memory_attention.*", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "-isysroot\\s*\\S+", dialect = Python);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "-isysroot\\s*\\S+", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "\\n\\s*\\*?", dialect = Python);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "\\n\\s*\\*?", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "\\(segment\\s*\\(start ([-\\d.]+) ([-\\d.]+)\\)\\s*\\(end ([-\\d.]+) ([-\\d.]+)\\)\\s*\\(width ([\\d.]+)\\)\\s*\\(layer \"([^\"]+)\"\\)\\s*\\(net \"([^\"]*)\"\\)",
    dialect = Python
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "\\(segment\\s*\\(start ([-\\d.]+) ([-\\d.]+)\\)\\s*\\(end ([-\\d.]+) ([-\\d.]+)\\)\\s*\\(width ([\\d.]+)\\)\\s*\\(layer \"([^\"]+)\"\\)\\s*\\(net \"([^\"]*)\"\\)",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "150 .* \\((\\d+) bytes\\)", dialect = Python);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "150 .* \\((\\d+) bytes\\)", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "<key>ProductUserVisibleVersion</key>\\s*<string>(.*?)</string>",
    dialect = Python
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "<key>ProductUserVisibleVersion</key>\\s*<string>(.*?)</string>",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "-\\s*\\[(.)\\]", dialect = Python);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "-\\s*\\[(.)\\]", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "\\-Copy\\d*\\.", dialect = Python);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "\\-Copy\\d*\\.", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "display:\\s*none", dialect = Python);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "display:\\s*none", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "\n                \\{.*\\}\n                ",
    dialect = Python
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "\n                \\{.*\\}\n                ",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "\\$\\{[a-zA-Z\\d_.]*\\}", dialect = Python);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "\\$\\{[a-zA-Z\\d_.]*\\}", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "/\\*.*\\*/", dialect = Python);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "/\\*.*\\*/", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "python\\s*module", dialect = Python);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "python\\s*module", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "function\\([^)]*\\)", dialect = Python);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "function\\([^)]*\\)", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "\\([^)]*\\)", dialect = Python);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "\\([^)]*\\)", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "double\\s*complex", dialect = Python);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "double\\s*complex", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "search notion for .*, then search again",
    dialect = Python
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "search notion for .*, then search again",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "\\[PLAN MODE\\].*approve", dialect = Python);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "\\[PLAN MODE\\].*approve", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "\\$Format:.*\\$", dialect = Python);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "\\$Format:.*\\$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "\\[[^]]*\\]", dialect = Python);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "\\[[^]]*\\]", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "abstract\\s*interface", dialect = Python);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "abstract\\s*interface", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "double\\s*precision", dialect = Python);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "double\\s*precision", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "block\\s*data", dialect = Python);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "block\\s*data", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "\\{\\{[^}]*\\}\\}", dialect = Python);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "\\{\\{[^}]*\\}\\}", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "Tool `http` returned:.*Budget Q1\\.xlsx",
    dialect = Python
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "Tool `http` returned:.*Budget Q1\\.xlsx",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 15453usize,
        id: "21c4a2802cfa04a0",
        pattern: "\\\\textbf\\{Access tier\\.\\}\\s*(\\w+)",
        engine: "Python re",
        url: "https://github.com/elliottower/evaluation-warrant-paper/blob/c3d9366bf766047eed6776bf6b96cea2baabd014/tools/verify_scope_scorecards.py#L40",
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
        index: 13591usize,
        id: "627134e37c2a66dc",
        pattern: "nplurals=\\s*(\\d+)",
        engine: "Python re",
        url: "https://github.com/django/django/blob/0b40210e4808937a7c0922e8b7502bff4752faa3/django/views/i18n.py#L149",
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
        index: 15320usize,
        id: "7b1343b0b9bacc5d",
        pattern: "<=\\s*(\\d+)",
        engine: "Python re",
        url: "https://github.com/m-faizan-tariq/free-claude-code-enhanced/blob/127d35320bb5d1f7df41548124dde264d73d57bc/src/free_claude_code/providers/openai_chat/output_cap.py#L30",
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
        index: 3397usize,
        id: "eefc900ff6b59822",
        pattern: "-isysroot\\s*(\\S+)",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/_osx_support.py#L345",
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
        index: 15477usize,
        id: "625329bf9ddc63d5",
        pattern: ">\\s*([^<>:]{2,30}):\\s*<[^>]*>\\s*([^<>]{1,50}?)\\s*<",
        engine: "Python re",
        url: "https://github.com/SpatariuRares/agente_immobiliare/blob/24694c4113619ebb00c51cba1ec6ecc81284ce4a/plugins/valuta-immobile/core/listing_parser.py#L43",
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
        index: 14935usize,
        id: "a3b33a28033cb759",
        pattern: "```json\\s*(.*?)\\s*```",
        engine: "Python re",
        url: "https://github.com/IPADS-SAI/MobiAgent/blob/4ee794021bb34a8de4d00c52ca8fa6f0065a45ff/collect/auto/server.py#L125",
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
        index: 330usize,
        id: "64b9b8953dac97c0",
        pattern: "#\\s*(\\w*)\\s*=([^#]*)#",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/_build_utils/conv_template.py#L158",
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
        index: 13546usize,
        id: "03aaf6f9ba8864f3",
        pattern: "memory_attention.*",
        engine: "Python re",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/models/edgetam_video/convert_edgetam_video_to_hf.py#L154",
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
        index: 3398usize,
        id: "942f0c937287b0b1",
        pattern: "-isysroot\\s*\\S+",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/_osx_support.py#L269",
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
        index: 8092usize,
        id: "cdb03e161d7c5683",
        pattern: "\\n\\s*\\*?",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/_build_utils/conv_template.py#L157",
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
        index: 15604usize,
        id: "88cfbc23ed4b0bd6",
        pattern: "\\(segment\\s*\\(start ([-\\d.]+) ([-\\d.]+)\\)\\s*\\(end ([-\\d.]+) ([-\\d.]+)\\)\\s*\\(width ([\\d.]+)\\)\\s*\\(layer \"([^\"]+)\"\\)\\s*\\(net \"([^\"]*)\"\\)",
        engine: "Python re",
        url: "https://github.com/MadsRudolph/personal-projects/blob/b352d67c341c3d7dba8bbf2f8f8f2e9c7e8800c2/Projects/Vinyl ADC/hardware/kicad/tools/pcb_report.py#L20",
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
        index: 3696usize,
        id: "22a8e3e3d6999e2f",
        pattern: "150 .* \\((\\d+) bytes\\)",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/ftplib.py#L802",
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
        index: 4407usize,
        id: "bba41358684b285e",
        pattern: "<key>ProductUserVisibleVersion</key>\\s*<string>(.*?)</string>",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/_osx_support.py#L107",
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
        index: 3383usize,
        id: "7029a00e123046be",
        pattern: "-\\s*\\[(.)\\]",
        engine: "Python re",
        url: "https://github.com/django/django/blob/0b40210e4808937a7c0922e8b7502bff4752faa3/scripts/pr_quality/check_pr.py#L399",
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
        index: 6588usize,
        id: "0a635ec602c8961d",
        pattern: "\\-Copy\\d*\\.",
        engine: "Python re",
        url: "https://github.com/jupyter/jupyter_server/blob/14b40e6717b4093628a748fd46ca86570405bc70/jupyter_server/services/contents/manager.py#L42",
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
        index: 13213usize,
        id: "0b6aab231ca48954",
        pattern: "display:\\s*none",
        engine: "Python re",
        url: "https://github.com/pandas-dev/pandas/blob/6eba694f5d8555717aea3acca35869537ba4856b/pandas/io/html.py#L615",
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
        index: 9usize,
        id: "0e5d4102cef43fab",
        pattern: "\n                \\{.*\\}\n                ",
        engine: "Python re",
        url: "https://github.com/sympy/sympy/blob/5746517ff8774ae6a1de9c4addd23be77161c7f8/sympy/parsing/mathematica.py#L328",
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
        index: 15011usize,
        id: "11bc9630f9d6b724",
        pattern: "\\$\\{[a-zA-Z\\d_.]*\\}",
        engine: "Python re",
        url: "https://github.com/ligang-cs/PseCo/blob/33b06eeebaf456213f7c2b0cb25122b81fa50897/ssod/utils/vars.py#L4",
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
        index: 14939usize,
        id: "12e8101e9e224243",
        pattern: "/\\*.*\\*/",
        engine: "Python re",
        url: "https://github.com/charliegerard/Epoc.js/blob/e7a3d6c7d38269f8afc0f0129b4d25e05224e1b1/build/gyp-mac-tool#L82",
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
        index: 13675usize,
        id: "1dcce5c54abf9c0c",
        pattern: "python\\s*module",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/crackfortran.py#L1028",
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
        index: 14915usize,
        id: "24ee2cdd212ca5f3",
        pattern: "function\\([^)]*\\)",
        engine: "Python re",
        url: "https://github.com/JuanBindez/pytubefix/blob/eeae13f5ee6dfb0e43124b654023ce93a3ac3bb5/pytubefix/parser.py#L160",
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
        index: 6521usize,
        id: "3619e47e9ac5a157",
        pattern: "\\([^)]*\\)",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/ext/autosummary/__init__.py#L478",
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
        index: 13221usize,
        id: "3e3a9c1aac2ac327",
        pattern: "double\\s*complex",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/crackfortran.py#L1568",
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
        index: 15197usize,
        id: "46566659e5bb0554",
        pattern: "search notion for .*, then search again",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L193",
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
        index: 15260usize,
        id: "4f4b3ed30750e052",
        pattern: "\\[PLAN MODE\\].*approve",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L840",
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
        index: 6267usize,
        id: "74231040915dd3d0",
        pattern: "\\$Format:.*\\$",
        engine: "Python re",
        url: "https://github.com/psf/black/blob/8947c48ef2077c3a301b03c1e814dc2e3f78436e/action/main.py#L26",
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
        index: 14930usize,
        id: "8153e26bcb609634",
        pattern: "\\[[^]]*\\]",
        engine: "Python re",
        url: "https://github.com/python-excel/xlrd/blob/60c4cff7b003234ea88fe933cf98a86588e830fb/xlrd/formatting.py#L455",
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
        index: 13045usize,
        id: "96b010c3cce7bda3",
        pattern: "abstract\\s*interface",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/crackfortran.py#L1030",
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
        index: 13222usize,
        id: "9a682af7dac9dfc7",
        pattern: "double\\s*precision",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/crackfortran.py#L1570",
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
        index: 13110usize,
        id: "a1f4c2a0fba6c77b",
        pattern: "block\\s*data",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/crackfortran.py#L1026",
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
        index: 15534usize,
        id: "ba8718620c852600",
        pattern: "\\{\\{[^}]*\\}\\}",
        engine: "Python re",
        url: "https://github.com/lucaspmarie-a11y/claude-skills-vault/blob/0285161d46732eef797781d03d0349a1071ba54a/plugins/antigravity-awesome-skills-claude/skills/pptx-official/ooxml/scripts/validation/base.py#L917",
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
        index: 15208usize,
        id: "c67688d9102d78b6",
        pattern: "Tool `http` returned:.*Budget Q1\\.xlsx",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L70",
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
    fn setup_native_21c4a2802cfa04a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_21C4A2802CFA04A0,
        GROUP_NAME,
        "count_python_textbf_access_tier_s_21c4a2802cfa04a0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_21c4a2802cfa04a0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_21c4a2802cfa04a0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_21c4a2802cfa04a0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_21c4a2802cfa04a0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_21c4a2802cfa04a0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_21c4a2802cfa04a0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_21c4a2802cfa04a0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_21c4a2802cfa04a0)]
    #[bench::space_run(args = (8usize), setup = setup_native_21c4a2802cfa04a0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_21c4a2802cfa04a0)]
    #[bench::alternating(args = (10usize), setup = setup_native_21c4a2802cfa04a0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_21c4a2802cfa04a0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_21c4a2802cfa04a0)]
    fn native_21c4a2802cfa04a0(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_21c4a2802cfa04a0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_21c4a2802cfa04a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_21C4A2802CFA04A0,
        GROUP_NAME,
        "count_rust_textbf_access_tier_s_21c4a2802cfa04a0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_21c4a2802cfa04a0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_21c4a2802cfa04a0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_21c4a2802cfa04a0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_21c4a2802cfa04a0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_21c4a2802cfa04a0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_21c4a2802cfa04a0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_21c4a2802cfa04a0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_21c4a2802cfa04a0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_21c4a2802cfa04a0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_21c4a2802cfa04a0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_21c4a2802cfa04a0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_21c4a2802cfa04a0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_21c4a2802cfa04a0)]
    fn rust_21c4a2802cfa04a0(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_21c4a2802cfa04a0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_21c4a2802cfa04a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_21C4A2802CFA04A0,
        GROUP_NAME,
        "count_rust_textbf_access_tier_s_21c4a2802cfa04a0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_21c4a2802cfa04a0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_21c4a2802cfa04a0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_21c4a2802cfa04a0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_21c4a2802cfa04a0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_21c4a2802cfa04a0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_21c4a2802cfa04a0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_21c4a2802cfa04a0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_21c4a2802cfa04a0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_21c4a2802cfa04a0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_21c4a2802cfa04a0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_21c4a2802cfa04a0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_21c4a2802cfa04a0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_21c4a2802cfa04a0)]
    fn reference_21c4a2802cfa04a0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_21c4a2802cfa04a0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_627134e37c2a66dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_627134E37C2A66DC,
        GROUP_NAME,
        "count_python_nplurals_s_d_627134e37c2a66dc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_627134e37c2a66dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_627134e37c2a66dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_627134e37c2a66dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_627134e37c2a66dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_627134e37c2a66dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_627134e37c2a66dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_627134e37c2a66dc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_627134e37c2a66dc)]
    #[bench::space_run(args = (8usize), setup = setup_native_627134e37c2a66dc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_627134e37c2a66dc)]
    #[bench::alternating(args = (10usize), setup = setup_native_627134e37c2a66dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_627134e37c2a66dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_627134e37c2a66dc)]
    fn native_627134e37c2a66dc(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_627134e37c2a66dc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_627134e37c2a66dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_627134E37C2A66DC,
        GROUP_NAME,
        "count_rust_nplurals_s_d_627134e37c2a66dc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_627134e37c2a66dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_627134e37c2a66dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_627134e37c2a66dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_627134e37c2a66dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_627134e37c2a66dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_627134e37c2a66dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_627134e37c2a66dc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_627134e37c2a66dc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_627134e37c2a66dc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_627134e37c2a66dc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_627134e37c2a66dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_627134e37c2a66dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_627134e37c2a66dc)]
    fn rust_627134e37c2a66dc(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_627134e37c2a66dc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_627134e37c2a66dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_627134E37C2A66DC,
        GROUP_NAME,
        "count_rust_nplurals_s_d_627134e37c2a66dc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_627134e37c2a66dc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_627134e37c2a66dc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_627134e37c2a66dc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_627134e37c2a66dc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_627134e37c2a66dc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_627134e37c2a66dc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_627134e37c2a66dc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_627134e37c2a66dc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_627134e37c2a66dc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_627134e37c2a66dc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_627134e37c2a66dc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_627134e37c2a66dc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_627134e37c2a66dc)]
    fn reference_627134e37c2a66dc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_627134e37c2a66dc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7b1343b0b9bacc5d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7B1343B0B9BACC5D,
        GROUP_NAME,
        "count_python_s_d_7b1343b0b9bacc5d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7b1343b0b9bacc5d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7b1343b0b9bacc5d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7b1343b0b9bacc5d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7b1343b0b9bacc5d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7b1343b0b9bacc5d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7b1343b0b9bacc5d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7b1343b0b9bacc5d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7b1343b0b9bacc5d)]
    #[bench::space_run(args = (8usize), setup = setup_native_7b1343b0b9bacc5d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7b1343b0b9bacc5d)]
    #[bench::alternating(args = (10usize), setup = setup_native_7b1343b0b9bacc5d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7b1343b0b9bacc5d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7b1343b0b9bacc5d)]
    fn native_7b1343b0b9bacc5d(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7b1343b0b9bacc5d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7b1343b0b9bacc5d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7B1343B0B9BACC5D, GROUP_NAME, "count_rust_s_d_7b1343b0b9bacc5d")]
    #[bench::empty(args = (0usize), setup = setup_rust_7b1343b0b9bacc5d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7b1343b0b9bacc5d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7b1343b0b9bacc5d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7b1343b0b9bacc5d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7b1343b0b9bacc5d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7b1343b0b9bacc5d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7b1343b0b9bacc5d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7b1343b0b9bacc5d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7b1343b0b9bacc5d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7b1343b0b9bacc5d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7b1343b0b9bacc5d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7b1343b0b9bacc5d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7b1343b0b9bacc5d)]
    fn rust_7b1343b0b9bacc5d(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7b1343b0b9bacc5d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7b1343b0b9bacc5d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7B1343B0B9BACC5D,
        GROUP_NAME,
        "count_rust_s_d_7b1343b0b9bacc5d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7b1343b0b9bacc5d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7b1343b0b9bacc5d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7b1343b0b9bacc5d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7b1343b0b9bacc5d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7b1343b0b9bacc5d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7b1343b0b9bacc5d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7b1343b0b9bacc5d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7b1343b0b9bacc5d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7b1343b0b9bacc5d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7b1343b0b9bacc5d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7b1343b0b9bacc5d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7b1343b0b9bacc5d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7b1343b0b9bacc5d)]
    fn reference_7b1343b0b9bacc5d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7b1343b0b9bacc5d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_eefc900ff6b59822(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EEFC900FF6B59822,
        GROUP_NAME,
        "count_python_isysroot_s_s_eefc900ff6b59822"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_eefc900ff6b59822)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_eefc900ff6b59822)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_eefc900ff6b59822)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_eefc900ff6b59822)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_eefc900ff6b59822)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_eefc900ff6b59822)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_eefc900ff6b59822)]
    #[bench::zero_run(args = (7usize), setup = setup_native_eefc900ff6b59822)]
    #[bench::space_run(args = (8usize), setup = setup_native_eefc900ff6b59822)]
    #[bench::newline_run(args = (9usize), setup = setup_native_eefc900ff6b59822)]
    #[bench::alternating(args = (10usize), setup = setup_native_eefc900ff6b59822)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_eefc900ff6b59822)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_eefc900ff6b59822)]
    fn native_eefc900ff6b59822(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_eefc900ff6b59822"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eefc900ff6b59822(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EEFC900FF6B59822,
        GROUP_NAME,
        "count_rust_isysroot_s_s_eefc900ff6b59822"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eefc900ff6b59822)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eefc900ff6b59822)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eefc900ff6b59822)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eefc900ff6b59822)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eefc900ff6b59822)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eefc900ff6b59822)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eefc900ff6b59822)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eefc900ff6b59822)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eefc900ff6b59822)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eefc900ff6b59822)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eefc900ff6b59822)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eefc900ff6b59822)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eefc900ff6b59822)]
    fn rust_eefc900ff6b59822(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eefc900ff6b59822"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eefc900ff6b59822(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EEFC900FF6B59822,
        GROUP_NAME,
        "count_rust_isysroot_s_s_eefc900ff6b59822"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eefc900ff6b59822)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eefc900ff6b59822)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eefc900ff6b59822)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eefc900ff6b59822)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eefc900ff6b59822)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eefc900ff6b59822)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eefc900ff6b59822)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eefc900ff6b59822)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eefc900ff6b59822)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eefc900ff6b59822)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eefc900ff6b59822)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eefc900ff6b59822)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eefc900ff6b59822)]
    fn reference_eefc900ff6b59822(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eefc900ff6b59822"
        );
        std::hint::black_box(result)
    }
    fn setup_native_625329bf9ddc63d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_625329BF9DDC63D5,
        GROUP_NAME,
        "count_python_s_2_30_s_625329bf9ddc63d5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_625329bf9ddc63d5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_625329bf9ddc63d5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_625329bf9ddc63d5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_625329bf9ddc63d5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_625329bf9ddc63d5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_625329bf9ddc63d5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_625329bf9ddc63d5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_625329bf9ddc63d5)]
    #[bench::space_run(args = (8usize), setup = setup_native_625329bf9ddc63d5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_625329bf9ddc63d5)]
    #[bench::alternating(args = (10usize), setup = setup_native_625329bf9ddc63d5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_625329bf9ddc63d5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_625329bf9ddc63d5)]
    fn native_625329bf9ddc63d5(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_625329bf9ddc63d5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_625329bf9ddc63d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_625329BF9DDC63D5,
        GROUP_NAME,
        "count_rust_s_2_30_s_625329bf9ddc63d5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_625329bf9ddc63d5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_625329bf9ddc63d5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_625329bf9ddc63d5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_625329bf9ddc63d5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_625329bf9ddc63d5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_625329bf9ddc63d5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_625329bf9ddc63d5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_625329bf9ddc63d5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_625329bf9ddc63d5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_625329bf9ddc63d5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_625329bf9ddc63d5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_625329bf9ddc63d5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_625329bf9ddc63d5)]
    fn rust_625329bf9ddc63d5(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_625329bf9ddc63d5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_625329bf9ddc63d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_625329BF9DDC63D5,
        GROUP_NAME,
        "count_rust_s_2_30_s_625329bf9ddc63d5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_625329bf9ddc63d5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_625329bf9ddc63d5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_625329bf9ddc63d5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_625329bf9ddc63d5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_625329bf9ddc63d5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_625329bf9ddc63d5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_625329bf9ddc63d5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_625329bf9ddc63d5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_625329bf9ddc63d5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_625329bf9ddc63d5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_625329bf9ddc63d5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_625329bf9ddc63d5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_625329bf9ddc63d5)]
    fn reference_625329bf9ddc63d5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_625329bf9ddc63d5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a3b33a28033cb759(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A3B33A28033CB759,
        GROUP_NAME,
        "count_python_json_s_s_a3b33a28033cb759"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a3b33a28033cb759)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a3b33a28033cb759)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a3b33a28033cb759)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a3b33a28033cb759)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a3b33a28033cb759)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a3b33a28033cb759)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a3b33a28033cb759)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a3b33a28033cb759)]
    #[bench::space_run(args = (8usize), setup = setup_native_a3b33a28033cb759)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a3b33a28033cb759)]
    #[bench::alternating(args = (10usize), setup = setup_native_a3b33a28033cb759)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a3b33a28033cb759)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a3b33a28033cb759)]
    fn native_a3b33a28033cb759(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a3b33a28033cb759"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a3b33a28033cb759(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A3B33A28033CB759,
        GROUP_NAME,
        "count_rust_json_s_s_a3b33a28033cb759"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a3b33a28033cb759)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a3b33a28033cb759)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a3b33a28033cb759)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a3b33a28033cb759)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a3b33a28033cb759)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a3b33a28033cb759)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a3b33a28033cb759)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a3b33a28033cb759)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a3b33a28033cb759)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a3b33a28033cb759)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a3b33a28033cb759)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a3b33a28033cb759)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a3b33a28033cb759)]
    fn rust_a3b33a28033cb759(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a3b33a28033cb759"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a3b33a28033cb759(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A3B33A28033CB759,
        GROUP_NAME,
        "count_rust_json_s_s_a3b33a28033cb759"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a3b33a28033cb759)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a3b33a28033cb759)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a3b33a28033cb759)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a3b33a28033cb759)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a3b33a28033cb759)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a3b33a28033cb759)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a3b33a28033cb759)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a3b33a28033cb759)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a3b33a28033cb759)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a3b33a28033cb759)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a3b33a28033cb759)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a3b33a28033cb759)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a3b33a28033cb759)]
    fn reference_a3b33a28033cb759(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a3b33a28033cb759"
        );
        std::hint::black_box(result)
    }
    fn setup_native_64b9b8953dac97c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_64B9B8953DAC97C0,
        GROUP_NAME,
        "count_python_s_w_s_64b9b8953dac97c0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_64b9b8953dac97c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_64b9b8953dac97c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_64b9b8953dac97c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_64b9b8953dac97c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_64b9b8953dac97c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_64b9b8953dac97c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_64b9b8953dac97c0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_64b9b8953dac97c0)]
    #[bench::space_run(args = (8usize), setup = setup_native_64b9b8953dac97c0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_64b9b8953dac97c0)]
    #[bench::alternating(args = (10usize), setup = setup_native_64b9b8953dac97c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_64b9b8953dac97c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_64b9b8953dac97c0)]
    fn native_64b9b8953dac97c0(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_64b9b8953dac97c0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_64b9b8953dac97c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_64B9B8953DAC97C0, GROUP_NAME, "count_rust_s_w_s_64b9b8953dac97c0")]
    #[bench::empty(args = (0usize), setup = setup_rust_64b9b8953dac97c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_64b9b8953dac97c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_64b9b8953dac97c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_64b9b8953dac97c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_64b9b8953dac97c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_64b9b8953dac97c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_64b9b8953dac97c0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_64b9b8953dac97c0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_64b9b8953dac97c0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_64b9b8953dac97c0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_64b9b8953dac97c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_64b9b8953dac97c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_64b9b8953dac97c0)]
    fn rust_64b9b8953dac97c0(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_64b9b8953dac97c0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_64b9b8953dac97c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_64B9B8953DAC97C0,
        GROUP_NAME,
        "count_rust_s_w_s_64b9b8953dac97c0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_64b9b8953dac97c0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_64b9b8953dac97c0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_64b9b8953dac97c0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_64b9b8953dac97c0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_64b9b8953dac97c0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_64b9b8953dac97c0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_64b9b8953dac97c0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_64b9b8953dac97c0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_64b9b8953dac97c0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_64b9b8953dac97c0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_64b9b8953dac97c0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_64b9b8953dac97c0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_64b9b8953dac97c0)]
    fn reference_64b9b8953dac97c0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_64b9b8953dac97c0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_03aaf6f9ba8864f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_03AAF6F9BA8864F3,
        GROUP_NAME,
        "count_rust_memory_attention_03aaf6f9ba8864f3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_03aaf6f9ba8864f3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_03aaf6f9ba8864f3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_03aaf6f9ba8864f3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_03aaf6f9ba8864f3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_03aaf6f9ba8864f3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_03aaf6f9ba8864f3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_03aaf6f9ba8864f3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_03aaf6f9ba8864f3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_03aaf6f9ba8864f3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_03aaf6f9ba8864f3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_03aaf6f9ba8864f3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_03aaf6f9ba8864f3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_03aaf6f9ba8864f3)]
    fn rust_03aaf6f9ba8864f3(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_03aaf6f9ba8864f3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_03aaf6f9ba8864f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_03AAF6F9BA8864F3,
        GROUP_NAME,
        "count_rust_memory_attention_03aaf6f9ba8864f3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_03aaf6f9ba8864f3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_03aaf6f9ba8864f3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_03aaf6f9ba8864f3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_03aaf6f9ba8864f3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_03aaf6f9ba8864f3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_03aaf6f9ba8864f3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_03aaf6f9ba8864f3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_03aaf6f9ba8864f3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_03aaf6f9ba8864f3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_03aaf6f9ba8864f3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_03aaf6f9ba8864f3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_03aaf6f9ba8864f3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_03aaf6f9ba8864f3)]
    fn reference_03aaf6f9ba8864f3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_03aaf6f9ba8864f3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_942f0c937287b0b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_942F0C937287B0B1,
        GROUP_NAME,
        "count_python_isysroot_s_s_942f0c937287b0b1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_942f0c937287b0b1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_942f0c937287b0b1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_942f0c937287b0b1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_942f0c937287b0b1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_942f0c937287b0b1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_942f0c937287b0b1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_942f0c937287b0b1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_942f0c937287b0b1)]
    #[bench::space_run(args = (8usize), setup = setup_native_942f0c937287b0b1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_942f0c937287b0b1)]
    #[bench::alternating(args = (10usize), setup = setup_native_942f0c937287b0b1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_942f0c937287b0b1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_942f0c937287b0b1)]
    fn native_942f0c937287b0b1(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_942f0c937287b0b1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_942f0c937287b0b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_942F0C937287B0B1,
        GROUP_NAME,
        "count_rust_isysroot_s_s_942f0c937287b0b1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_942f0c937287b0b1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_942f0c937287b0b1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_942f0c937287b0b1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_942f0c937287b0b1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_942f0c937287b0b1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_942f0c937287b0b1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_942f0c937287b0b1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_942f0c937287b0b1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_942f0c937287b0b1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_942f0c937287b0b1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_942f0c937287b0b1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_942f0c937287b0b1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_942f0c937287b0b1)]
    fn rust_942f0c937287b0b1(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_942f0c937287b0b1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_942f0c937287b0b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_942F0C937287B0B1,
        GROUP_NAME,
        "count_rust_isysroot_s_s_942f0c937287b0b1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_942f0c937287b0b1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_942f0c937287b0b1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_942f0c937287b0b1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_942f0c937287b0b1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_942f0c937287b0b1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_942f0c937287b0b1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_942f0c937287b0b1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_942f0c937287b0b1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_942f0c937287b0b1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_942f0c937287b0b1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_942f0c937287b0b1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_942f0c937287b0b1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_942f0c937287b0b1)]
    fn reference_942f0c937287b0b1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_942f0c937287b0b1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cdb03e161d7c5683(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CDB03E161D7C5683,
        GROUP_NAME,
        "count_python_n_s_cdb03e161d7c5683"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cdb03e161d7c5683)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cdb03e161d7c5683)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cdb03e161d7c5683)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cdb03e161d7c5683)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cdb03e161d7c5683)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cdb03e161d7c5683)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cdb03e161d7c5683)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cdb03e161d7c5683)]
    #[bench::space_run(args = (8usize), setup = setup_native_cdb03e161d7c5683)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cdb03e161d7c5683)]
    #[bench::alternating(args = (10usize), setup = setup_native_cdb03e161d7c5683)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cdb03e161d7c5683)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cdb03e161d7c5683)]
    fn native_cdb03e161d7c5683(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cdb03e161d7c5683"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cdb03e161d7c5683(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_CDB03E161D7C5683, GROUP_NAME, "count_rust_n_s_cdb03e161d7c5683")]
    #[bench::empty(args = (0usize), setup = setup_rust_cdb03e161d7c5683)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cdb03e161d7c5683)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cdb03e161d7c5683)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cdb03e161d7c5683)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cdb03e161d7c5683)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cdb03e161d7c5683)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cdb03e161d7c5683)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cdb03e161d7c5683)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cdb03e161d7c5683)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cdb03e161d7c5683)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cdb03e161d7c5683)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cdb03e161d7c5683)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cdb03e161d7c5683)]
    fn rust_cdb03e161d7c5683(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cdb03e161d7c5683"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cdb03e161d7c5683(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CDB03E161D7C5683,
        GROUP_NAME,
        "count_rust_n_s_cdb03e161d7c5683"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cdb03e161d7c5683)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cdb03e161d7c5683)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cdb03e161d7c5683)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cdb03e161d7c5683)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cdb03e161d7c5683)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cdb03e161d7c5683)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cdb03e161d7c5683)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cdb03e161d7c5683)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cdb03e161d7c5683)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cdb03e161d7c5683)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cdb03e161d7c5683)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cdb03e161d7c5683)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cdb03e161d7c5683)]
    fn reference_cdb03e161d7c5683(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cdb03e161d7c5683"
        );
        std::hint::black_box(result)
    }
    fn setup_native_88cfbc23ed4b0bd6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_88CFBC23ED4B0BD6,
        GROUP_NAME,
        "count_python_segment_s_start_d_88cfbc23ed4b0bd6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_88cfbc23ed4b0bd6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_88cfbc23ed4b0bd6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_88cfbc23ed4b0bd6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_88cfbc23ed4b0bd6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_88cfbc23ed4b0bd6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_88cfbc23ed4b0bd6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_88cfbc23ed4b0bd6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_88cfbc23ed4b0bd6)]
    #[bench::space_run(args = (8usize), setup = setup_native_88cfbc23ed4b0bd6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_88cfbc23ed4b0bd6)]
    #[bench::alternating(args = (10usize), setup = setup_native_88cfbc23ed4b0bd6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_88cfbc23ed4b0bd6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_88cfbc23ed4b0bd6)]
    fn native_88cfbc23ed4b0bd6(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_88cfbc23ed4b0bd6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_88cfbc23ed4b0bd6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_88CFBC23ED4B0BD6,
        GROUP_NAME,
        "count_rust_segment_s_start_d_88cfbc23ed4b0bd6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_88cfbc23ed4b0bd6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_88cfbc23ed4b0bd6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_88cfbc23ed4b0bd6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_88cfbc23ed4b0bd6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_88cfbc23ed4b0bd6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_88cfbc23ed4b0bd6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_88cfbc23ed4b0bd6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_88cfbc23ed4b0bd6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_88cfbc23ed4b0bd6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_88cfbc23ed4b0bd6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_88cfbc23ed4b0bd6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_88cfbc23ed4b0bd6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_88cfbc23ed4b0bd6)]
    fn rust_88cfbc23ed4b0bd6(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_88cfbc23ed4b0bd6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_88cfbc23ed4b0bd6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_88CFBC23ED4B0BD6,
        GROUP_NAME,
        "count_rust_segment_s_start_d_88cfbc23ed4b0bd6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_88cfbc23ed4b0bd6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_88cfbc23ed4b0bd6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_88cfbc23ed4b0bd6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_88cfbc23ed4b0bd6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_88cfbc23ed4b0bd6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_88cfbc23ed4b0bd6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_88cfbc23ed4b0bd6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_88cfbc23ed4b0bd6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_88cfbc23ed4b0bd6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_88cfbc23ed4b0bd6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_88cfbc23ed4b0bd6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_88cfbc23ed4b0bd6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_88cfbc23ed4b0bd6)]
    fn reference_88cfbc23ed4b0bd6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_88cfbc23ed4b0bd6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_22a8e3e3d6999e2f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_22A8E3E3D6999E2F,
        GROUP_NAME,
        "count_python_150_d_bytes_22a8e3e3d6999e2f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_22a8e3e3d6999e2f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_22a8e3e3d6999e2f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_22a8e3e3d6999e2f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_22a8e3e3d6999e2f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_22a8e3e3d6999e2f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_22a8e3e3d6999e2f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_22a8e3e3d6999e2f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_22a8e3e3d6999e2f)]
    #[bench::space_run(args = (8usize), setup = setup_native_22a8e3e3d6999e2f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_22a8e3e3d6999e2f)]
    #[bench::alternating(args = (10usize), setup = setup_native_22a8e3e3d6999e2f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_22a8e3e3d6999e2f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_22a8e3e3d6999e2f)]
    fn native_22a8e3e3d6999e2f(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_22a8e3e3d6999e2f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_22a8e3e3d6999e2f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_22A8E3E3D6999E2F,
        GROUP_NAME,
        "count_rust_150_d_bytes_22a8e3e3d6999e2f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_22a8e3e3d6999e2f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_22a8e3e3d6999e2f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_22a8e3e3d6999e2f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_22a8e3e3d6999e2f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_22a8e3e3d6999e2f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_22a8e3e3d6999e2f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_22a8e3e3d6999e2f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_22a8e3e3d6999e2f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_22a8e3e3d6999e2f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_22a8e3e3d6999e2f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_22a8e3e3d6999e2f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_22a8e3e3d6999e2f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_22a8e3e3d6999e2f)]
    fn rust_22a8e3e3d6999e2f(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_22a8e3e3d6999e2f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_22a8e3e3d6999e2f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_22A8E3E3D6999E2F,
        GROUP_NAME,
        "count_rust_150_d_bytes_22a8e3e3d6999e2f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_22a8e3e3d6999e2f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_22a8e3e3d6999e2f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_22a8e3e3d6999e2f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_22a8e3e3d6999e2f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_22a8e3e3d6999e2f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_22a8e3e3d6999e2f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_22a8e3e3d6999e2f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_22a8e3e3d6999e2f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_22a8e3e3d6999e2f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_22a8e3e3d6999e2f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_22a8e3e3d6999e2f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_22a8e3e3d6999e2f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_22a8e3e3d6999e2f)]
    fn reference_22a8e3e3d6999e2f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_22a8e3e3d6999e2f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bba41358684b285e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BBA41358684B285E,
        GROUP_NAME,
        "count_python_key_productuservisibleversio_bba41358684b285e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bba41358684b285e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bba41358684b285e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bba41358684b285e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bba41358684b285e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bba41358684b285e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bba41358684b285e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bba41358684b285e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bba41358684b285e)]
    #[bench::space_run(args = (8usize), setup = setup_native_bba41358684b285e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bba41358684b285e)]
    #[bench::alternating(args = (10usize), setup = setup_native_bba41358684b285e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bba41358684b285e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bba41358684b285e)]
    fn native_bba41358684b285e(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bba41358684b285e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bba41358684b285e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BBA41358684B285E,
        GROUP_NAME,
        "count_rust_key_productuservisibleversio_bba41358684b285e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bba41358684b285e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bba41358684b285e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bba41358684b285e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bba41358684b285e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bba41358684b285e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bba41358684b285e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bba41358684b285e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bba41358684b285e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bba41358684b285e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bba41358684b285e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bba41358684b285e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bba41358684b285e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bba41358684b285e)]
    fn rust_bba41358684b285e(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bba41358684b285e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bba41358684b285e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BBA41358684B285E,
        GROUP_NAME,
        "count_rust_key_productuservisibleversio_bba41358684b285e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bba41358684b285e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bba41358684b285e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bba41358684b285e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bba41358684b285e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bba41358684b285e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bba41358684b285e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bba41358684b285e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bba41358684b285e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bba41358684b285e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bba41358684b285e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bba41358684b285e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bba41358684b285e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bba41358684b285e)]
    fn reference_bba41358684b285e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bba41358684b285e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7029a00e123046be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_7029A00E123046BE, GROUP_NAME, "count_python_s_7029a00e123046be")]
    #[bench::empty(args = (0usize), setup = setup_native_7029a00e123046be)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7029a00e123046be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7029a00e123046be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7029a00e123046be)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7029a00e123046be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7029a00e123046be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7029a00e123046be)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7029a00e123046be)]
    #[bench::space_run(args = (8usize), setup = setup_native_7029a00e123046be)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7029a00e123046be)]
    #[bench::alternating(args = (10usize), setup = setup_native_7029a00e123046be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7029a00e123046be)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7029a00e123046be)]
    fn native_7029a00e123046be(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7029a00e123046be"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7029a00e123046be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7029A00E123046BE, GROUP_NAME, "count_rust_s_7029a00e123046be")]
    #[bench::empty(args = (0usize), setup = setup_rust_7029a00e123046be)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7029a00e123046be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7029a00e123046be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7029a00e123046be)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7029a00e123046be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7029a00e123046be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7029a00e123046be)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7029a00e123046be)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7029a00e123046be)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7029a00e123046be)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7029a00e123046be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7029a00e123046be)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7029a00e123046be)]
    fn rust_7029a00e123046be(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7029a00e123046be"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7029a00e123046be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7029A00E123046BE,
        GROUP_NAME,
        "count_rust_s_7029a00e123046be"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7029a00e123046be)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7029a00e123046be)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7029a00e123046be)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7029a00e123046be)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7029a00e123046be)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7029a00e123046be)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7029a00e123046be)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7029a00e123046be)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7029a00e123046be)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7029a00e123046be)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7029a00e123046be)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7029a00e123046be)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7029a00e123046be)]
    fn reference_7029a00e123046be(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7029a00e123046be"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0a635ec602c8961d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0A635EC602C8961D,
        GROUP_NAME,
        "count_rust_copy_d_0a635ec602c8961d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0a635ec602c8961d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0a635ec602c8961d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0a635ec602c8961d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0a635ec602c8961d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0a635ec602c8961d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0a635ec602c8961d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0a635ec602c8961d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0a635ec602c8961d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0a635ec602c8961d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0a635ec602c8961d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0a635ec602c8961d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0a635ec602c8961d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0a635ec602c8961d)]
    fn rust_0a635ec602c8961d(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0a635ec602c8961d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0a635ec602c8961d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0A635EC602C8961D,
        GROUP_NAME,
        "count_rust_copy_d_0a635ec602c8961d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0a635ec602c8961d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0a635ec602c8961d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0a635ec602c8961d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0a635ec602c8961d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0a635ec602c8961d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0a635ec602c8961d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0a635ec602c8961d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0a635ec602c8961d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0a635ec602c8961d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0a635ec602c8961d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0a635ec602c8961d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0a635ec602c8961d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0a635ec602c8961d)]
    fn reference_0a635ec602c8961d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0a635ec602c8961d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0b6aab231ca48954(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0B6AAB231CA48954,
        GROUP_NAME,
        "count_python_display_s_none_0b6aab231ca48954"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0b6aab231ca48954)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0b6aab231ca48954)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0b6aab231ca48954)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0b6aab231ca48954)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0b6aab231ca48954)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0b6aab231ca48954)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0b6aab231ca48954)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0b6aab231ca48954)]
    #[bench::space_run(args = (8usize), setup = setup_native_0b6aab231ca48954)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0b6aab231ca48954)]
    #[bench::alternating(args = (10usize), setup = setup_native_0b6aab231ca48954)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0b6aab231ca48954)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0b6aab231ca48954)]
    fn native_0b6aab231ca48954(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0b6aab231ca48954"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0b6aab231ca48954(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0B6AAB231CA48954,
        GROUP_NAME,
        "count_rust_display_s_none_0b6aab231ca48954"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0b6aab231ca48954)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0b6aab231ca48954)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0b6aab231ca48954)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0b6aab231ca48954)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0b6aab231ca48954)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0b6aab231ca48954)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0b6aab231ca48954)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0b6aab231ca48954)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0b6aab231ca48954)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0b6aab231ca48954)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0b6aab231ca48954)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0b6aab231ca48954)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0b6aab231ca48954)]
    fn rust_0b6aab231ca48954(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0b6aab231ca48954"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0b6aab231ca48954(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0B6AAB231CA48954,
        GROUP_NAME,
        "count_rust_display_s_none_0b6aab231ca48954"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0b6aab231ca48954)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0b6aab231ca48954)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0b6aab231ca48954)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0b6aab231ca48954)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0b6aab231ca48954)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0b6aab231ca48954)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0b6aab231ca48954)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0b6aab231ca48954)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0b6aab231ca48954)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0b6aab231ca48954)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0b6aab231ca48954)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0b6aab231ca48954)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0b6aab231ca48954)]
    fn reference_0b6aab231ca48954(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0b6aab231ca48954"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0e5d4102cef43fab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0E5D4102CEF43FAB,
        GROUP_NAME,
        "count_rust_pattern_0e5d4102cef43fab"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0e5d4102cef43fab)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0e5d4102cef43fab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0e5d4102cef43fab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0e5d4102cef43fab)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0e5d4102cef43fab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0e5d4102cef43fab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0e5d4102cef43fab)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0e5d4102cef43fab)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0e5d4102cef43fab)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0e5d4102cef43fab)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0e5d4102cef43fab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0e5d4102cef43fab)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0e5d4102cef43fab)]
    fn rust_0e5d4102cef43fab(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0e5d4102cef43fab"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0e5d4102cef43fab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0E5D4102CEF43FAB,
        GROUP_NAME,
        "count_rust_pattern_0e5d4102cef43fab"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0e5d4102cef43fab)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0e5d4102cef43fab)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0e5d4102cef43fab)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0e5d4102cef43fab)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0e5d4102cef43fab)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0e5d4102cef43fab)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0e5d4102cef43fab)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0e5d4102cef43fab)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0e5d4102cef43fab)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0e5d4102cef43fab)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0e5d4102cef43fab)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0e5d4102cef43fab)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0e5d4102cef43fab)]
    fn reference_0e5d4102cef43fab(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0e5d4102cef43fab"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_11bc9630f9d6b724(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_11BC9630F9D6B724,
        GROUP_NAME,
        "count_rust_a_za_z_d_11bc9630f9d6b724"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_11bc9630f9d6b724)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_11bc9630f9d6b724)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_11bc9630f9d6b724)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_11bc9630f9d6b724)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_11bc9630f9d6b724)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_11bc9630f9d6b724)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_11bc9630f9d6b724)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_11bc9630f9d6b724)]
    #[bench::space_run(args = (8usize), setup = setup_rust_11bc9630f9d6b724)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_11bc9630f9d6b724)]
    #[bench::alternating(args = (10usize), setup = setup_rust_11bc9630f9d6b724)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_11bc9630f9d6b724)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_11bc9630f9d6b724)]
    fn rust_11bc9630f9d6b724(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_11bc9630f9d6b724"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_11bc9630f9d6b724(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_11BC9630F9D6B724,
        GROUP_NAME,
        "count_rust_a_za_z_d_11bc9630f9d6b724"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_11bc9630f9d6b724)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_11bc9630f9d6b724)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_11bc9630f9d6b724)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_11bc9630f9d6b724)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_11bc9630f9d6b724)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_11bc9630f9d6b724)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_11bc9630f9d6b724)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_11bc9630f9d6b724)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_11bc9630f9d6b724)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_11bc9630f9d6b724)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_11bc9630f9d6b724)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_11bc9630f9d6b724)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_11bc9630f9d6b724)]
    fn reference_11bc9630f9d6b724(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_11bc9630f9d6b724"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_12e8101e9e224243(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_12E8101E9E224243,
        GROUP_NAME,
        "count_rust_pattern_12e8101e9e224243"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_12e8101e9e224243)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_12e8101e9e224243)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_12e8101e9e224243)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_12e8101e9e224243)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_12e8101e9e224243)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_12e8101e9e224243)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_12e8101e9e224243)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_12e8101e9e224243)]
    #[bench::space_run(args = (8usize), setup = setup_rust_12e8101e9e224243)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_12e8101e9e224243)]
    #[bench::alternating(args = (10usize), setup = setup_rust_12e8101e9e224243)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_12e8101e9e224243)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_12e8101e9e224243)]
    fn rust_12e8101e9e224243(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_12e8101e9e224243"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_12e8101e9e224243(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_12E8101E9E224243,
        GROUP_NAME,
        "count_rust_pattern_12e8101e9e224243"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_12e8101e9e224243)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_12e8101e9e224243)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_12e8101e9e224243)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_12e8101e9e224243)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_12e8101e9e224243)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_12e8101e9e224243)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_12e8101e9e224243)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_12e8101e9e224243)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_12e8101e9e224243)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_12e8101e9e224243)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_12e8101e9e224243)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_12e8101e9e224243)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_12e8101e9e224243)]
    fn reference_12e8101e9e224243(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_12e8101e9e224243"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1dcce5c54abf9c0c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1DCCE5C54ABF9C0C,
        GROUP_NAME,
        "count_python_python_s_module_1dcce5c54abf9c0c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1dcce5c54abf9c0c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1dcce5c54abf9c0c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1dcce5c54abf9c0c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1dcce5c54abf9c0c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1dcce5c54abf9c0c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1dcce5c54abf9c0c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1dcce5c54abf9c0c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1dcce5c54abf9c0c)]
    #[bench::space_run(args = (8usize), setup = setup_native_1dcce5c54abf9c0c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1dcce5c54abf9c0c)]
    #[bench::alternating(args = (10usize), setup = setup_native_1dcce5c54abf9c0c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1dcce5c54abf9c0c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1dcce5c54abf9c0c)]
    fn native_1dcce5c54abf9c0c(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1dcce5c54abf9c0c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1dcce5c54abf9c0c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1DCCE5C54ABF9C0C,
        GROUP_NAME,
        "count_rust_python_s_module_1dcce5c54abf9c0c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1dcce5c54abf9c0c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1dcce5c54abf9c0c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1dcce5c54abf9c0c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1dcce5c54abf9c0c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1dcce5c54abf9c0c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1dcce5c54abf9c0c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1dcce5c54abf9c0c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1dcce5c54abf9c0c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1dcce5c54abf9c0c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1dcce5c54abf9c0c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1dcce5c54abf9c0c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1dcce5c54abf9c0c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1dcce5c54abf9c0c)]
    fn rust_1dcce5c54abf9c0c(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1dcce5c54abf9c0c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1dcce5c54abf9c0c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1DCCE5C54ABF9C0C,
        GROUP_NAME,
        "count_rust_python_s_module_1dcce5c54abf9c0c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1dcce5c54abf9c0c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1dcce5c54abf9c0c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1dcce5c54abf9c0c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1dcce5c54abf9c0c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1dcce5c54abf9c0c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1dcce5c54abf9c0c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1dcce5c54abf9c0c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1dcce5c54abf9c0c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1dcce5c54abf9c0c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1dcce5c54abf9c0c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1dcce5c54abf9c0c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1dcce5c54abf9c0c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1dcce5c54abf9c0c)]
    fn reference_1dcce5c54abf9c0c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1dcce5c54abf9c0c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_24ee2cdd212ca5f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_24EE2CDD212CA5F3,
        GROUP_NAME,
        "count_rust_function_24ee2cdd212ca5f3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_24ee2cdd212ca5f3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_24ee2cdd212ca5f3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_24ee2cdd212ca5f3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_24ee2cdd212ca5f3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_24ee2cdd212ca5f3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_24ee2cdd212ca5f3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_24ee2cdd212ca5f3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_24ee2cdd212ca5f3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_24ee2cdd212ca5f3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_24ee2cdd212ca5f3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_24ee2cdd212ca5f3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_24ee2cdd212ca5f3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_24ee2cdd212ca5f3)]
    fn rust_24ee2cdd212ca5f3(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_24ee2cdd212ca5f3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_24ee2cdd212ca5f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_24EE2CDD212CA5F3,
        GROUP_NAME,
        "count_rust_function_24ee2cdd212ca5f3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_24ee2cdd212ca5f3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_24ee2cdd212ca5f3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_24ee2cdd212ca5f3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_24ee2cdd212ca5f3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_24ee2cdd212ca5f3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_24ee2cdd212ca5f3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_24ee2cdd212ca5f3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_24ee2cdd212ca5f3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_24ee2cdd212ca5f3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_24ee2cdd212ca5f3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_24ee2cdd212ca5f3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_24ee2cdd212ca5f3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_24ee2cdd212ca5f3)]
    fn reference_24ee2cdd212ca5f3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_24ee2cdd212ca5f3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3619e47e9ac5a157(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3619E47E9AC5A157,
        GROUP_NAME,
        "count_rust_pattern_3619e47e9ac5a157"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3619e47e9ac5a157)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3619e47e9ac5a157)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3619e47e9ac5a157)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3619e47e9ac5a157)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3619e47e9ac5a157)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3619e47e9ac5a157)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3619e47e9ac5a157)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3619e47e9ac5a157)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3619e47e9ac5a157)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3619e47e9ac5a157)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3619e47e9ac5a157)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3619e47e9ac5a157)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3619e47e9ac5a157)]
    fn rust_3619e47e9ac5a157(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3619e47e9ac5a157"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3619e47e9ac5a157(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3619E47E9AC5A157,
        GROUP_NAME,
        "count_rust_pattern_3619e47e9ac5a157"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3619e47e9ac5a157)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3619e47e9ac5a157)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3619e47e9ac5a157)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3619e47e9ac5a157)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3619e47e9ac5a157)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3619e47e9ac5a157)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3619e47e9ac5a157)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3619e47e9ac5a157)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3619e47e9ac5a157)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3619e47e9ac5a157)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3619e47e9ac5a157)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3619e47e9ac5a157)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3619e47e9ac5a157)]
    fn reference_3619e47e9ac5a157(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3619e47e9ac5a157"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3e3a9c1aac2ac327(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3E3A9C1AAC2AC327,
        GROUP_NAME,
        "count_python_double_s_complex_3e3a9c1aac2ac327"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3e3a9c1aac2ac327)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3e3a9c1aac2ac327)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3e3a9c1aac2ac327)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3e3a9c1aac2ac327)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3e3a9c1aac2ac327)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3e3a9c1aac2ac327)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3e3a9c1aac2ac327)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3e3a9c1aac2ac327)]
    #[bench::space_run(args = (8usize), setup = setup_native_3e3a9c1aac2ac327)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3e3a9c1aac2ac327)]
    #[bench::alternating(args = (10usize), setup = setup_native_3e3a9c1aac2ac327)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3e3a9c1aac2ac327)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3e3a9c1aac2ac327)]
    fn native_3e3a9c1aac2ac327(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3e3a9c1aac2ac327"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3e3a9c1aac2ac327(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3E3A9C1AAC2AC327,
        GROUP_NAME,
        "count_rust_double_s_complex_3e3a9c1aac2ac327"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3e3a9c1aac2ac327)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3e3a9c1aac2ac327)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3e3a9c1aac2ac327)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3e3a9c1aac2ac327)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3e3a9c1aac2ac327)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3e3a9c1aac2ac327)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3e3a9c1aac2ac327)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3e3a9c1aac2ac327)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3e3a9c1aac2ac327)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3e3a9c1aac2ac327)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3e3a9c1aac2ac327)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3e3a9c1aac2ac327)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3e3a9c1aac2ac327)]
    fn rust_3e3a9c1aac2ac327(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3e3a9c1aac2ac327"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3e3a9c1aac2ac327(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3E3A9C1AAC2AC327,
        GROUP_NAME,
        "count_rust_double_s_complex_3e3a9c1aac2ac327"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3e3a9c1aac2ac327)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3e3a9c1aac2ac327)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3e3a9c1aac2ac327)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3e3a9c1aac2ac327)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3e3a9c1aac2ac327)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3e3a9c1aac2ac327)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3e3a9c1aac2ac327)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3e3a9c1aac2ac327)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3e3a9c1aac2ac327)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3e3a9c1aac2ac327)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3e3a9c1aac2ac327)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3e3a9c1aac2ac327)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3e3a9c1aac2ac327)]
    fn reference_3e3a9c1aac2ac327(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3e3a9c1aac2ac327"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_46566659e5bb0554(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_46566659E5BB0554,
        GROUP_NAME,
        "count_rust_search_notion_for_then_46566659e5bb0554"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_46566659e5bb0554)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_46566659e5bb0554)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_46566659e5bb0554)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_46566659e5bb0554)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_46566659e5bb0554)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_46566659e5bb0554)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_46566659e5bb0554)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_46566659e5bb0554)]
    #[bench::space_run(args = (8usize), setup = setup_rust_46566659e5bb0554)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_46566659e5bb0554)]
    #[bench::alternating(args = (10usize), setup = setup_rust_46566659e5bb0554)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_46566659e5bb0554)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_46566659e5bb0554)]
    fn rust_46566659e5bb0554(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_46566659e5bb0554"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_46566659e5bb0554(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_46566659E5BB0554,
        GROUP_NAME,
        "count_rust_search_notion_for_then_46566659e5bb0554"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_46566659e5bb0554)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_46566659e5bb0554)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_46566659e5bb0554)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_46566659e5bb0554)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_46566659e5bb0554)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_46566659e5bb0554)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_46566659e5bb0554)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_46566659e5bb0554)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_46566659e5bb0554)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_46566659e5bb0554)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_46566659e5bb0554)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_46566659e5bb0554)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_46566659e5bb0554)]
    fn reference_46566659e5bb0554(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_46566659e5bb0554"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4f4b3ed30750e052(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4F4B3ED30750E052,
        GROUP_NAME,
        "count_rust_plan_mode_approve_4f4b3ed30750e052"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4f4b3ed30750e052)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4f4b3ed30750e052)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4f4b3ed30750e052)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4f4b3ed30750e052)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4f4b3ed30750e052)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4f4b3ed30750e052)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4f4b3ed30750e052)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4f4b3ed30750e052)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4f4b3ed30750e052)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4f4b3ed30750e052)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4f4b3ed30750e052)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4f4b3ed30750e052)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4f4b3ed30750e052)]
    fn rust_4f4b3ed30750e052(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4f4b3ed30750e052"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4f4b3ed30750e052(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4F4B3ED30750E052,
        GROUP_NAME,
        "count_rust_plan_mode_approve_4f4b3ed30750e052"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4f4b3ed30750e052)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4f4b3ed30750e052)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4f4b3ed30750e052)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4f4b3ed30750e052)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4f4b3ed30750e052)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4f4b3ed30750e052)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4f4b3ed30750e052)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4f4b3ed30750e052)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4f4b3ed30750e052)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4f4b3ed30750e052)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4f4b3ed30750e052)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4f4b3ed30750e052)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4f4b3ed30750e052)]
    fn reference_4f4b3ed30750e052(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4f4b3ed30750e052"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_74231040915dd3d0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_74231040915DD3D0,
        GROUP_NAME,
        "count_rust_format_74231040915dd3d0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_74231040915dd3d0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_74231040915dd3d0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_74231040915dd3d0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_74231040915dd3d0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_74231040915dd3d0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_74231040915dd3d0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_74231040915dd3d0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_74231040915dd3d0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_74231040915dd3d0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_74231040915dd3d0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_74231040915dd3d0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_74231040915dd3d0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_74231040915dd3d0)]
    fn rust_74231040915dd3d0(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_74231040915dd3d0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_74231040915dd3d0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_74231040915DD3D0,
        GROUP_NAME,
        "count_rust_format_74231040915dd3d0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_74231040915dd3d0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_74231040915dd3d0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_74231040915dd3d0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_74231040915dd3d0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_74231040915dd3d0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_74231040915dd3d0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_74231040915dd3d0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_74231040915dd3d0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_74231040915dd3d0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_74231040915dd3d0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_74231040915dd3d0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_74231040915dd3d0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_74231040915dd3d0)]
    fn reference_74231040915dd3d0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_74231040915dd3d0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8153e26bcb609634(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8153E26BCB609634,
        GROUP_NAME,
        "count_rust_pattern_8153e26bcb609634"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8153e26bcb609634)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8153e26bcb609634)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8153e26bcb609634)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8153e26bcb609634)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8153e26bcb609634)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8153e26bcb609634)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8153e26bcb609634)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8153e26bcb609634)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8153e26bcb609634)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8153e26bcb609634)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8153e26bcb609634)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8153e26bcb609634)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8153e26bcb609634)]
    fn rust_8153e26bcb609634(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8153e26bcb609634"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8153e26bcb609634(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8153E26BCB609634,
        GROUP_NAME,
        "count_rust_pattern_8153e26bcb609634"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8153e26bcb609634)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8153e26bcb609634)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8153e26bcb609634)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8153e26bcb609634)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8153e26bcb609634)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8153e26bcb609634)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8153e26bcb609634)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8153e26bcb609634)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8153e26bcb609634)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8153e26bcb609634)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8153e26bcb609634)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8153e26bcb609634)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8153e26bcb609634)]
    fn reference_8153e26bcb609634(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8153e26bcb609634"
        );
        std::hint::black_box(result)
    }
    fn setup_native_96b010c3cce7bda3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_96B010C3CCE7BDA3,
        GROUP_NAME,
        "count_python_abstract_s_interface_96b010c3cce7bda3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_96b010c3cce7bda3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_96b010c3cce7bda3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_96b010c3cce7bda3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_96b010c3cce7bda3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_96b010c3cce7bda3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_96b010c3cce7bda3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_96b010c3cce7bda3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_96b010c3cce7bda3)]
    #[bench::space_run(args = (8usize), setup = setup_native_96b010c3cce7bda3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_96b010c3cce7bda3)]
    #[bench::alternating(args = (10usize), setup = setup_native_96b010c3cce7bda3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_96b010c3cce7bda3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_96b010c3cce7bda3)]
    fn native_96b010c3cce7bda3(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_96b010c3cce7bda3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_96b010c3cce7bda3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_96B010C3CCE7BDA3,
        GROUP_NAME,
        "count_rust_abstract_s_interface_96b010c3cce7bda3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_96b010c3cce7bda3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_96b010c3cce7bda3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_96b010c3cce7bda3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_96b010c3cce7bda3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_96b010c3cce7bda3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_96b010c3cce7bda3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_96b010c3cce7bda3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_96b010c3cce7bda3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_96b010c3cce7bda3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_96b010c3cce7bda3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_96b010c3cce7bda3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_96b010c3cce7bda3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_96b010c3cce7bda3)]
    fn rust_96b010c3cce7bda3(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_96b010c3cce7bda3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_96b010c3cce7bda3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_96B010C3CCE7BDA3,
        GROUP_NAME,
        "count_rust_abstract_s_interface_96b010c3cce7bda3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_96b010c3cce7bda3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_96b010c3cce7bda3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_96b010c3cce7bda3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_96b010c3cce7bda3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_96b010c3cce7bda3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_96b010c3cce7bda3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_96b010c3cce7bda3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_96b010c3cce7bda3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_96b010c3cce7bda3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_96b010c3cce7bda3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_96b010c3cce7bda3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_96b010c3cce7bda3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_96b010c3cce7bda3)]
    fn reference_96b010c3cce7bda3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_96b010c3cce7bda3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9a682af7dac9dfc7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9A682AF7DAC9DFC7,
        GROUP_NAME,
        "count_python_double_s_precision_9a682af7dac9dfc7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9a682af7dac9dfc7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9a682af7dac9dfc7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9a682af7dac9dfc7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9a682af7dac9dfc7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9a682af7dac9dfc7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9a682af7dac9dfc7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9a682af7dac9dfc7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9a682af7dac9dfc7)]
    #[bench::space_run(args = (8usize), setup = setup_native_9a682af7dac9dfc7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9a682af7dac9dfc7)]
    #[bench::alternating(args = (10usize), setup = setup_native_9a682af7dac9dfc7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9a682af7dac9dfc7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9a682af7dac9dfc7)]
    fn native_9a682af7dac9dfc7(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9a682af7dac9dfc7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9a682af7dac9dfc7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9A682AF7DAC9DFC7,
        GROUP_NAME,
        "count_rust_double_s_precision_9a682af7dac9dfc7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9a682af7dac9dfc7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9a682af7dac9dfc7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9a682af7dac9dfc7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9a682af7dac9dfc7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9a682af7dac9dfc7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9a682af7dac9dfc7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9a682af7dac9dfc7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9a682af7dac9dfc7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9a682af7dac9dfc7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9a682af7dac9dfc7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9a682af7dac9dfc7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9a682af7dac9dfc7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9a682af7dac9dfc7)]
    fn rust_9a682af7dac9dfc7(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9a682af7dac9dfc7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9a682af7dac9dfc7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9A682AF7DAC9DFC7,
        GROUP_NAME,
        "count_rust_double_s_precision_9a682af7dac9dfc7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9a682af7dac9dfc7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9a682af7dac9dfc7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9a682af7dac9dfc7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9a682af7dac9dfc7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9a682af7dac9dfc7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9a682af7dac9dfc7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9a682af7dac9dfc7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9a682af7dac9dfc7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9a682af7dac9dfc7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9a682af7dac9dfc7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9a682af7dac9dfc7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9a682af7dac9dfc7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9a682af7dac9dfc7)]
    fn reference_9a682af7dac9dfc7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9a682af7dac9dfc7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a1f4c2a0fba6c77b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A1F4C2A0FBA6C77B,
        GROUP_NAME,
        "count_python_block_s_data_a1f4c2a0fba6c77b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a1f4c2a0fba6c77b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a1f4c2a0fba6c77b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a1f4c2a0fba6c77b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a1f4c2a0fba6c77b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a1f4c2a0fba6c77b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a1f4c2a0fba6c77b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a1f4c2a0fba6c77b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a1f4c2a0fba6c77b)]
    #[bench::space_run(args = (8usize), setup = setup_native_a1f4c2a0fba6c77b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a1f4c2a0fba6c77b)]
    #[bench::alternating(args = (10usize), setup = setup_native_a1f4c2a0fba6c77b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a1f4c2a0fba6c77b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a1f4c2a0fba6c77b)]
    fn native_a1f4c2a0fba6c77b(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a1f4c2a0fba6c77b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a1f4c2a0fba6c77b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A1F4C2A0FBA6C77B,
        GROUP_NAME,
        "count_rust_block_s_data_a1f4c2a0fba6c77b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a1f4c2a0fba6c77b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a1f4c2a0fba6c77b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a1f4c2a0fba6c77b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a1f4c2a0fba6c77b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a1f4c2a0fba6c77b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a1f4c2a0fba6c77b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a1f4c2a0fba6c77b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a1f4c2a0fba6c77b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a1f4c2a0fba6c77b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a1f4c2a0fba6c77b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a1f4c2a0fba6c77b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a1f4c2a0fba6c77b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a1f4c2a0fba6c77b)]
    fn rust_a1f4c2a0fba6c77b(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a1f4c2a0fba6c77b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a1f4c2a0fba6c77b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A1F4C2A0FBA6C77B,
        GROUP_NAME,
        "count_rust_block_s_data_a1f4c2a0fba6c77b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a1f4c2a0fba6c77b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a1f4c2a0fba6c77b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a1f4c2a0fba6c77b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a1f4c2a0fba6c77b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a1f4c2a0fba6c77b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a1f4c2a0fba6c77b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a1f4c2a0fba6c77b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a1f4c2a0fba6c77b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a1f4c2a0fba6c77b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a1f4c2a0fba6c77b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a1f4c2a0fba6c77b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a1f4c2a0fba6c77b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a1f4c2a0fba6c77b)]
    fn reference_a1f4c2a0fba6c77b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a1f4c2a0fba6c77b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ba8718620c852600(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BA8718620C852600,
        GROUP_NAME,
        "count_rust_pattern_ba8718620c852600"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ba8718620c852600)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ba8718620c852600)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ba8718620c852600)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ba8718620c852600)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ba8718620c852600)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ba8718620c852600)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ba8718620c852600)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ba8718620c852600)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ba8718620c852600)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ba8718620c852600)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ba8718620c852600)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ba8718620c852600)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ba8718620c852600)]
    fn rust_ba8718620c852600(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ba8718620c852600"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ba8718620c852600(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BA8718620C852600,
        GROUP_NAME,
        "count_rust_pattern_ba8718620c852600"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ba8718620c852600)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ba8718620c852600)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ba8718620c852600)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ba8718620c852600)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ba8718620c852600)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ba8718620c852600)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ba8718620c852600)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ba8718620c852600)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ba8718620c852600)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ba8718620c852600)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ba8718620c852600)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ba8718620c852600)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ba8718620c852600)]
    fn reference_ba8718620c852600(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ba8718620c852600"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c67688d9102d78b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C67688D9102D78B6,
        GROUP_NAME,
        "count_rust_tool_http_returned_budget_c67688d9102d78b6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c67688d9102d78b6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c67688d9102d78b6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c67688d9102d78b6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c67688d9102d78b6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c67688d9102d78b6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c67688d9102d78b6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c67688d9102d78b6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c67688d9102d78b6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c67688d9102d78b6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c67688d9102d78b6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c67688d9102d78b6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c67688d9102d78b6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c67688d9102d78b6)]
    fn rust_c67688d9102d78b6(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c67688d9102d78b6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c67688d9102d78b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C67688D9102D78B6,
        GROUP_NAME,
        "count_rust_tool_http_returned_budget_c67688d9102d78b6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c67688d9102d78b6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c67688d9102d78b6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c67688d9102d78b6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c67688d9102d78b6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c67688d9102d78b6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c67688d9102d78b6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c67688d9102d78b6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c67688d9102d78b6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c67688d9102d78b6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c67688d9102d78b6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c67688d9102d78b6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c67688d9102d78b6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c67688d9102d78b6)]
    fn reference_c67688d9102d78b6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c67688d9102d78b6"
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
                criterion::BenchmarkId::new(NATIVE_21C4A2802CFA04A0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_21c4a2802cfa04a0(regime);
                    bencher.iter(|| native_21c4a2802cfa04a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_21C4A2802CFA04A0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_21c4a2802cfa04a0(regime);
                    bencher.iter(|| rust_21c4a2802cfa04a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_21C4A2802CFA04A0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_21c4a2802cfa04a0(regime);
                    bencher.iter(|| reference_21c4a2802cfa04a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_627134E37C2A66DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_627134e37c2a66dc(regime);
                    bencher.iter(|| native_627134e37c2a66dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_627134E37C2A66DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_627134e37c2a66dc(regime);
                    bencher.iter(|| rust_627134e37c2a66dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_627134E37C2A66DC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_627134e37c2a66dc(regime);
                    bencher.iter(|| reference_627134e37c2a66dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7B1343B0B9BACC5D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7b1343b0b9bacc5d(regime);
                    bencher.iter(|| native_7b1343b0b9bacc5d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7B1343B0B9BACC5D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7b1343b0b9bacc5d(regime);
                    bencher.iter(|| rust_7b1343b0b9bacc5d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7B1343B0B9BACC5D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7b1343b0b9bacc5d(regime);
                    bencher.iter(|| reference_7b1343b0b9bacc5d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EEFC900FF6B59822.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_eefc900ff6b59822(regime);
                    bencher.iter(|| native_eefc900ff6b59822(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EEFC900FF6B59822.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eefc900ff6b59822(regime);
                    bencher.iter(|| rust_eefc900ff6b59822(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EEFC900FF6B59822.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eefc900ff6b59822(regime);
                    bencher.iter(|| reference_eefc900ff6b59822(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_625329BF9DDC63D5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_625329bf9ddc63d5(regime);
                    bencher.iter(|| native_625329bf9ddc63d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_625329BF9DDC63D5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_625329bf9ddc63d5(regime);
                    bencher.iter(|| rust_625329bf9ddc63d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_625329BF9DDC63D5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_625329bf9ddc63d5(regime);
                    bencher.iter(|| reference_625329bf9ddc63d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A3B33A28033CB759.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a3b33a28033cb759(regime);
                    bencher.iter(|| native_a3b33a28033cb759(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A3B33A28033CB759.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a3b33a28033cb759(regime);
                    bencher.iter(|| rust_a3b33a28033cb759(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A3B33A28033CB759.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a3b33a28033cb759(regime);
                    bencher.iter(|| reference_a3b33a28033cb759(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_64B9B8953DAC97C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_64b9b8953dac97c0(regime);
                    bencher.iter(|| native_64b9b8953dac97c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_64B9B8953DAC97C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_64b9b8953dac97c0(regime);
                    bencher.iter(|| rust_64b9b8953dac97c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_64B9B8953DAC97C0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_64b9b8953dac97c0(regime);
                    bencher.iter(|| reference_64b9b8953dac97c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_03AAF6F9BA8864F3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_03aaf6f9ba8864f3(regime);
                    bencher.iter(|| rust_03aaf6f9ba8864f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_03AAF6F9BA8864F3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_03aaf6f9ba8864f3(regime);
                    bencher.iter(|| reference_03aaf6f9ba8864f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_942F0C937287B0B1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_942f0c937287b0b1(regime);
                    bencher.iter(|| native_942f0c937287b0b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_942F0C937287B0B1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_942f0c937287b0b1(regime);
                    bencher.iter(|| rust_942f0c937287b0b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_942F0C937287B0B1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_942f0c937287b0b1(regime);
                    bencher.iter(|| reference_942f0c937287b0b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CDB03E161D7C5683.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cdb03e161d7c5683(regime);
                    bencher.iter(|| native_cdb03e161d7c5683(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CDB03E161D7C5683.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cdb03e161d7c5683(regime);
                    bencher.iter(|| rust_cdb03e161d7c5683(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CDB03E161D7C5683.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cdb03e161d7c5683(regime);
                    bencher.iter(|| reference_cdb03e161d7c5683(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_88CFBC23ED4B0BD6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_88cfbc23ed4b0bd6(regime);
                    bencher.iter(|| native_88cfbc23ed4b0bd6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_88CFBC23ED4B0BD6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_88cfbc23ed4b0bd6(regime);
                    bencher.iter(|| rust_88cfbc23ed4b0bd6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_88CFBC23ED4B0BD6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_88cfbc23ed4b0bd6(regime);
                    bencher.iter(|| reference_88cfbc23ed4b0bd6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_22A8E3E3D6999E2F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_22a8e3e3d6999e2f(regime);
                    bencher.iter(|| native_22a8e3e3d6999e2f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_22A8E3E3D6999E2F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_22a8e3e3d6999e2f(regime);
                    bencher.iter(|| rust_22a8e3e3d6999e2f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_22A8E3E3D6999E2F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_22a8e3e3d6999e2f(regime);
                    bencher.iter(|| reference_22a8e3e3d6999e2f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BBA41358684B285E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bba41358684b285e(regime);
                    bencher.iter(|| native_bba41358684b285e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BBA41358684B285E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bba41358684b285e(regime);
                    bencher.iter(|| rust_bba41358684b285e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BBA41358684B285E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bba41358684b285e(regime);
                    bencher.iter(|| reference_bba41358684b285e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7029A00E123046BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7029a00e123046be(regime);
                    bencher.iter(|| native_7029a00e123046be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7029A00E123046BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7029a00e123046be(regime);
                    bencher.iter(|| rust_7029a00e123046be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7029A00E123046BE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7029a00e123046be(regime);
                    bencher.iter(|| reference_7029a00e123046be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0A635EC602C8961D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0a635ec602c8961d(regime);
                    bencher.iter(|| rust_0a635ec602c8961d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0A635EC602C8961D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0a635ec602c8961d(regime);
                    bencher.iter(|| reference_0a635ec602c8961d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0B6AAB231CA48954.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0b6aab231ca48954(regime);
                    bencher.iter(|| native_0b6aab231ca48954(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0B6AAB231CA48954.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0b6aab231ca48954(regime);
                    bencher.iter(|| rust_0b6aab231ca48954(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0B6AAB231CA48954.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0b6aab231ca48954(regime);
                    bencher.iter(|| reference_0b6aab231ca48954(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0E5D4102CEF43FAB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0e5d4102cef43fab(regime);
                    bencher.iter(|| rust_0e5d4102cef43fab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0E5D4102CEF43FAB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0e5d4102cef43fab(regime);
                    bencher.iter(|| reference_0e5d4102cef43fab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_11BC9630F9D6B724.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_11bc9630f9d6b724(regime);
                    bencher.iter(|| rust_11bc9630f9d6b724(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_11BC9630F9D6B724.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_11bc9630f9d6b724(regime);
                    bencher.iter(|| reference_11bc9630f9d6b724(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_12E8101E9E224243.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_12e8101e9e224243(regime);
                    bencher.iter(|| rust_12e8101e9e224243(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_12E8101E9E224243.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_12e8101e9e224243(regime);
                    bencher.iter(|| reference_12e8101e9e224243(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1DCCE5C54ABF9C0C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1dcce5c54abf9c0c(regime);
                    bencher.iter(|| native_1dcce5c54abf9c0c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1DCCE5C54ABF9C0C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1dcce5c54abf9c0c(regime);
                    bencher.iter(|| rust_1dcce5c54abf9c0c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1DCCE5C54ABF9C0C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1dcce5c54abf9c0c(regime);
                    bencher.iter(|| reference_1dcce5c54abf9c0c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_24EE2CDD212CA5F3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_24ee2cdd212ca5f3(regime);
                    bencher.iter(|| rust_24ee2cdd212ca5f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_24EE2CDD212CA5F3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_24ee2cdd212ca5f3(regime);
                    bencher.iter(|| reference_24ee2cdd212ca5f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3619E47E9AC5A157.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3619e47e9ac5a157(regime);
                    bencher.iter(|| rust_3619e47e9ac5a157(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3619E47E9AC5A157.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3619e47e9ac5a157(regime);
                    bencher.iter(|| reference_3619e47e9ac5a157(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3E3A9C1AAC2AC327.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3e3a9c1aac2ac327(regime);
                    bencher.iter(|| native_3e3a9c1aac2ac327(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3E3A9C1AAC2AC327.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3e3a9c1aac2ac327(regime);
                    bencher.iter(|| rust_3e3a9c1aac2ac327(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3E3A9C1AAC2AC327.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3e3a9c1aac2ac327(regime);
                    bencher.iter(|| reference_3e3a9c1aac2ac327(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_46566659E5BB0554.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_46566659e5bb0554(regime);
                    bencher.iter(|| rust_46566659e5bb0554(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_46566659E5BB0554.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_46566659e5bb0554(regime);
                    bencher.iter(|| reference_46566659e5bb0554(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4F4B3ED30750E052.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4f4b3ed30750e052(regime);
                    bencher.iter(|| rust_4f4b3ed30750e052(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4F4B3ED30750E052.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4f4b3ed30750e052(regime);
                    bencher.iter(|| reference_4f4b3ed30750e052(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_74231040915DD3D0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_74231040915dd3d0(regime);
                    bencher.iter(|| rust_74231040915dd3d0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_74231040915DD3D0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_74231040915dd3d0(regime);
                    bencher.iter(|| reference_74231040915dd3d0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8153E26BCB609634.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8153e26bcb609634(regime);
                    bencher.iter(|| rust_8153e26bcb609634(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8153E26BCB609634.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8153e26bcb609634(regime);
                    bencher.iter(|| reference_8153e26bcb609634(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_96B010C3CCE7BDA3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_96b010c3cce7bda3(regime);
                    bencher.iter(|| native_96b010c3cce7bda3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_96B010C3CCE7BDA3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_96b010c3cce7bda3(regime);
                    bencher.iter(|| rust_96b010c3cce7bda3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_96B010C3CCE7BDA3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_96b010c3cce7bda3(regime);
                    bencher.iter(|| reference_96b010c3cce7bda3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9A682AF7DAC9DFC7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9a682af7dac9dfc7(regime);
                    bencher.iter(|| native_9a682af7dac9dfc7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9A682AF7DAC9DFC7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9a682af7dac9dfc7(regime);
                    bencher.iter(|| rust_9a682af7dac9dfc7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9A682AF7DAC9DFC7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9a682af7dac9dfc7(regime);
                    bencher.iter(|| reference_9a682af7dac9dfc7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A1F4C2A0FBA6C77B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a1f4c2a0fba6c77b(regime);
                    bencher.iter(|| native_a1f4c2a0fba6c77b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A1F4C2A0FBA6C77B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a1f4c2a0fba6c77b(regime);
                    bencher.iter(|| rust_a1f4c2a0fba6c77b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A1F4C2A0FBA6C77B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a1f4c2a0fba6c77b(regime);
                    bencher.iter(|| reference_a1f4c2a0fba6c77b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BA8718620C852600.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ba8718620c852600(regime);
                    bencher.iter(|| rust_ba8718620c852600(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BA8718620C852600.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ba8718620c852600(regime);
                    bencher.iter(|| reference_ba8718620c852600(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C67688D9102D78B6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c67688d9102d78b6(regime);
                    bencher.iter(|| rust_c67688d9102d78b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C67688D9102D78B6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c67688d9102d78b6(regime);
                    bencher.iter(|| reference_c67688d9102d78b6(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_21C4A2802CFA04A0 , RUST_21C4A2802CFA04A0 , REFERENCE_21C4A2802CFA04A0 , NATIVE_627134E37C2A66DC , RUST_627134E37C2A66DC , REFERENCE_627134E37C2A66DC , NATIVE_7B1343B0B9BACC5D , RUST_7B1343B0B9BACC5D , REFERENCE_7B1343B0B9BACC5D , NATIVE_EEFC900FF6B59822 , RUST_EEFC900FF6B59822 , REFERENCE_EEFC900FF6B59822 , NATIVE_625329BF9DDC63D5 , RUST_625329BF9DDC63D5 , REFERENCE_625329BF9DDC63D5 , NATIVE_A3B33A28033CB759 , RUST_A3B33A28033CB759 , REFERENCE_A3B33A28033CB759 , NATIVE_64B9B8953DAC97C0 , RUST_64B9B8953DAC97C0 , REFERENCE_64B9B8953DAC97C0 , RUST_03AAF6F9BA8864F3 , REFERENCE_03AAF6F9BA8864F3 , NATIVE_942F0C937287B0B1 , RUST_942F0C937287B0B1 , REFERENCE_942F0C937287B0B1 , NATIVE_CDB03E161D7C5683 , RUST_CDB03E161D7C5683 , REFERENCE_CDB03E161D7C5683 , NATIVE_88CFBC23ED4B0BD6 , RUST_88CFBC23ED4B0BD6 , REFERENCE_88CFBC23ED4B0BD6 , NATIVE_22A8E3E3D6999E2F , RUST_22A8E3E3D6999E2F , REFERENCE_22A8E3E3D6999E2F , NATIVE_BBA41358684B285E , RUST_BBA41358684B285E , REFERENCE_BBA41358684B285E , NATIVE_7029A00E123046BE , RUST_7029A00E123046BE , REFERENCE_7029A00E123046BE , RUST_0A635EC602C8961D , REFERENCE_0A635EC602C8961D , NATIVE_0B6AAB231CA48954 , RUST_0B6AAB231CA48954 , REFERENCE_0B6AAB231CA48954 , RUST_0E5D4102CEF43FAB , REFERENCE_0E5D4102CEF43FAB , RUST_11BC9630F9D6B724 , REFERENCE_11BC9630F9D6B724 , RUST_12E8101E9E224243 , REFERENCE_12E8101E9E224243 , NATIVE_1DCCE5C54ABF9C0C , RUST_1DCCE5C54ABF9C0C , REFERENCE_1DCCE5C54ABF9C0C , RUST_24EE2CDD212CA5F3 , REFERENCE_24EE2CDD212CA5F3 , RUST_3619E47E9AC5A157 , REFERENCE_3619E47E9AC5A157 , NATIVE_3E3A9C1AAC2AC327 , RUST_3E3A9C1AAC2AC327 , REFERENCE_3E3A9C1AAC2AC327 , RUST_46566659E5BB0554 , REFERENCE_46566659E5BB0554 , RUST_4F4B3ED30750E052 , REFERENCE_4F4B3ED30750E052 , RUST_74231040915DD3D0 , REFERENCE_74231040915DD3D0 , RUST_8153E26BCB609634 , REFERENCE_8153E26BCB609634 , NATIVE_96B010C3CCE7BDA3 , RUST_96B010C3CCE7BDA3 , REFERENCE_96B010C3CCE7BDA3 , NATIVE_9A682AF7DAC9DFC7 , RUST_9A682AF7DAC9DFC7 , REFERENCE_9A682AF7DAC9DFC7 , NATIVE_A1F4C2A0FBA6C77B , RUST_A1F4C2A0FBA6C77B , REFERENCE_A1F4C2A0FBA6C77B , RUST_BA8718620C852600 , REFERENCE_BA8718620C852600 , RUST_C67688D9102D78B6 , REFERENCE_C67688D9102D78B6] , } , } ,);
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
