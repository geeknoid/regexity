//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_repeat_unicode_013";
regexity::regex!(Native0, "https?://[\\w./\\-:%?=&+#~@]+", dialect = Python);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "https?://[\\w./\\-:%?=&+#~@]+", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "https?://[^\\s\"\\'\\)\\]\\}<>\\\\]+",
    dialect = Python
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "https?://[^\\s\"\\'\\)\\]\\}<>\\\\]+",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "https?://[^/]+", dialect = Python);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "https?://[^/]+", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "\n   =\\?            # literal =?\n   [^?]*          # charset\n   \\?             # literal ?\n   [qQbB]         # literal 'q' or 'b', case insensitive\n   \\?             # literal ?\n  .*?             # encoded word\n  \\?=             # literal ?=\n",
    dialect = Python
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "\n   =\\?            # literal =?\n   [^?]*          # charset\n   \\?             # literal ?\n   [qQbB]         # literal 'q' or 'b', case insensitive\n   \\?             # literal ?\n  .*?             # encoded word\n  \\?=             # literal ?=\n",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "TGOS.tgHash=\"([a-zA-Z\\d/\\-_+=]*)\"",
    dialect = Python
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "TGOS.tgHash=\"([a-zA-Z\\d/\\-_+=]*)\"",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "memory_encoder.o_proj.*", dialect = Python);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "memory_encoder.o_proj.*", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "object_pointer_proj.layers.(\\d+).*",
    dialect = Python
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "object_pointer_proj.layers.(\\d+).*", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "mlp.experts.\\d+.", dialect = Python);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "mlp.experts.\\d+.", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "mask_decoder.pred_obj_score_head.layers.(\\d+).*",
    dialect = Python
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "mask_decoder.pred_obj_score_head.layers.(\\d+).*",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "vision_encoder.neck.convs.(\\d+).conv",
    dialect = Python
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "vision_encoder.neck.convs.(\\d+).conv",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "vision_encoder.backbone.blocks.(\\d+).mlp.layers.(\\d+).*",
    dialect = Python
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "vision_encoder.backbone.blocks.(\\d+).mlp.layers.(\\d+).*",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "mask_decoder.transformer.layers.(\\d+).mlp.layers.(\\d+).*",
    dialect = Python
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "mask_decoder.transformer.layers.(\\d+).mlp.layers.(\\d+).*",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "£([0-9,]*[0-9])", dialect = Python);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "£([0-9,]*[0-9])", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "<summary>⚠\u{fe0f} Outside diff range comments \\(\\d+\\)</summary>",
    dialect = Python
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "<summary>⚠\u{fe0f} Outside diff range comments \\(\\d+\\)</summary>",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "<summary>🧹 Nitpick comments \\(\\d+\\)</summary>",
    dialect = Python
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "<summary>🧹 Nitpick comments \\(\\d+\\)</summary>",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "\\u20b9\\s*([\\d,]+)", dialect = Python);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "\\u20b9\\s*([\\d,]+)", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "[^A-Za-z0-9.]+", dialect = Python);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "[^A-Za-z0-9.]+", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "[^a-zA-Z0-9._]+", dialect = Python);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "[^a-zA-Z0-9._]+", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "[^,}\\]\\t\\n#]+", dialect = Python);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "[^,}\\]\\t\\n#]+", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "[a-z0-9àèéìòù']+", dialect = Python);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "[a-z0-9àèéìòù']+", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "[^.\\w\\s-]+", dialect = Python);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "[^.\\w\\s-]+", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "[^A-Z0-9 ]+", dialect = Python);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "[^A-Z0-9 ]+", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "[。．！？!?\\n]+", dialect = Python);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "[。．！？!?\\n]+", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "[\\w!#$%&'*+\\-.^`|~]+", dialect = Python);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "[\\w!#$%&'*+\\-.^`|~]+", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "[!\\x23-\\x7E\\x80-\\xff]+", dialect = Python);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "[!\\x23-\\x7E\\x80-\\xff]+", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "[^A-Za-z0-9.-]+", dialect = Python);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "[^A-Za-z0-9.-]+", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "\\D+", dialect = Python);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "\\D+", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "[^\\w\\s-]+", dialect = Python);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "[^\\w\\s-]+", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "[\\w!#$%&'()*+\\-./:<=>?@\\[\\]^`{|}~]*",
    dialect = Python
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "[\\w!#$%&'()*+\\-./:<=>?@\\[\\]^`{|}~]*",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
static ENTRIES: [support::Entry; 29usize] = [
    support::Entry {
        local: 0usize,
        index: 15597usize,
        id: "33174adafadafd10",
        pattern: "https?://[\\w./\\-:%?=&+#~@]+",
        engine: "Python re",
        url: "https://github.com/aliakarma/trustguard/blob/8969406685e7db00fcafac9ac8d284704a099b78/trustguard/baselines/inputs.py#L52",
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
        index: 15602usize,
        id: "64615acaf295bae9",
        pattern: "https?://[^\\s\"\\'\\)\\]\\}<>\\\\]+",
        engine: "Python re",
        url: "https://github.com/suldaancl-cmd/skills/blob/255671c7dbce8a496103b07615049266e0dc979a/scripts/build_second_brain.py#L145",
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
        index: 13420usize,
        id: "9e81fc410f1d9855",
        pattern: "https?://[^/]+",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/extractor/brightcove.py#L894",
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
        index: 63usize,
        id: "36b9196c3239b22e",
        pattern: "\n   =\\?            # literal =?\n   [^?]*          # charset\n   \\?             # literal ?\n   [qQbB]         # literal 'q' or 'b', case insensitive\n   \\?             # literal ?\n  .*?             # encoded word\n  \\?=             # literal ?=\n",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/email/_header_value_parser.py#L117",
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
        index: 14929usize,
        id: "bd942f87320537d0",
        pattern: "TGOS.tgHash=\"([a-zA-Z\\d/\\-_+=]*)\"",
        engine: "Python re",
        url: "https://github.com/DenisCarriere/geocoder/blob/39b9999ec70e61da9fa52fe9fe82a261ad70fa8b/geocoder/tgos.py#L171",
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
        index: 13547usize,
        id: "96c99cfd5ea4e930",
        pattern: "memory_encoder.o_proj.*",
        engine: "Python re",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/models/edgetam/convert_edgetam_to_hf.py#L165",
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
        index: 13595usize,
        id: "b0ad045bf3ffe0f8",
        pattern: "object_pointer_proj.layers.(\\d+).*",
        engine: "Python re",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/models/edgetam/convert_edgetam_to_hf.py#L168",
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
        index: 13551usize,
        id: "382e38bffcda587e",
        pattern: "mlp.experts.\\d+.",
        engine: "Python re",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/modeling_gguf_pytorch_utils.py#L119",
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
        index: 13536usize,
        id: "b02ea4066ab1a69b",
        pattern: "mask_decoder.pred_obj_score_head.layers.(\\d+).*",
        engine: "Python re",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/models/edgetam/convert_edgetam_to_hf.py#L142",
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
        index: 13892usize,
        id: "7a93a9cd2954e8a0",
        pattern: "vision_encoder.neck.convs.(\\d+).conv",
        engine: "Python re",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/models/edgetam/convert_edgetam_to_hf.py#L161",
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
        index: 13891usize,
        id: "54dbb6ce9a1dccda",
        pattern: "vision_encoder.backbone.blocks.(\\d+).mlp.layers.(\\d+).*",
        engine: "Python re",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/models/edgetam/convert_edgetam_to_hf.py#L126",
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
        index: 13537usize,
        id: "820492e620e7cb28",
        pattern: "mask_decoder.transformer.layers.(\\d+).mlp.layers.(\\d+).*",
        engine: "Python re",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/models/edgetam/convert_edgetam_to_hf.py#L134",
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
        index: 13983usize,
        id: "f9e35f5d733169d9",
        pattern: "£([0-9,]*[0-9])",
        engine: "Python regex",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/models/clvp/number_normalizer.py#L209",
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
        index: 15484usize,
        id: "9c203d2a018da54f",
        pattern: "<summary>⚠\u{fe0f} Outside diff range comments \\(\\d+\\)</summary>",
        engine: "Python re",
        url: "https://github.com/nanase/claude-skills/blob/0d752060e7f7b2a3a792494088bdb4ad04a69a06/plugins/flow/skills/pr-review-loop/scripts/pr_findings.py#L22",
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
        index: 15485usize,
        id: "f7714f7d1ac42061",
        pattern: "<summary>🧹 Nitpick comments \\(\\d+\\)</summary>",
        engine: "Python re",
        url: "https://github.com/nanase/claude-skills/blob/0d752060e7f7b2a3a792494088bdb4ad04a69a06/plugins/flow/skills/pr-review-loop/scripts/pr_findings.py#L23",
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
        index: 15164usize,
        id: "ad0f67a078161b20",
        pattern: "\\u20b9\\s*([\\d,]+)",
        engine: "Python re",
        url: "https://github.com/intel-retail/voice-enabled-interactions/blob/c6c7309d634c4af36f3701c7e8bc960bdfe79d04/smart-kiosk-assistant/rag-service/scripts/generate_sample_qna.py#L355",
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
        index: 5936usize,
        id: "154d3884a831db5c",
        pattern: "[^A-Za-z0-9.]+",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_internal/utils/egg_link.py#L29",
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
        index: 6089usize,
        id: "164db854ae3ec179",
        pattern: "[^a-zA-Z0-9._]+",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/util/nodes.py#L564",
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
        index: 5866usize,
        id: "200f60a536a68543",
        pattern: "[^,}\\]\\t\\n#]+",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/devscripts/tomlparse.py#L30",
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
        index: 15105usize,
        id: "249b14e8d424911b",
        pattern: "[a-z0-9àèéìòù']+",
        engine: "Python re",
        url: "https://github.com/microsoft/cat-agent-skills/blob/7bd5608a21b8a83129fd460a7e6e89663774458e/submissions/agent-performance-triage/scripts/cluster_queries.py#L55",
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
        index: 5888usize,
        id: "4793edea741db311",
        pattern: "[^.\\w\\s-]+",
        engine: "Python re",
        url: "https://github.com/scikit-learn/scikit-learn/blob/a456b324bc68cf86ef4394f36debe83d829fb124/sklearn/datasets/_base.py#L1559",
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
        index: 15133usize,
        id: "508e699876971792",
        pattern: "[^A-Z0-9 ]+",
        engine: "Python re",
        url: "https://github.com/CccccJin/Affordable-Drug-Alternatives/blob/a2fb4ab76cb9b98b90947803e8e0d1c9f873613f/Changjin/subst_data/structures.py#L55",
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
        index: 15125usize,
        id: "6e08172e0432ada8",
        pattern: "[。．！？!?\\n]+",
        engine: "Python re",
        url: "https://github.com/jozobeer/mojiemoji-plugin/blob/48a3099a93e6efe9093c6a001275f51c7b33bd49/plugins/mojiemoji-plugin/packages/mojiemoji-core/src/mojiemoji/lib/sentence.py#L13",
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
        index: 5786usize,
        id: "87943dc093a5f2c7",
        pattern: "[\\w!#$%&'*+\\-.^`|~]+",
        engine: "Python re",
        url: "https://github.com/pallets/werkzeug/blob/0005c79e09bae5f4cc2bd8ccd468d7dafe24a455/src/werkzeug/http.py#L541",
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
        index: 5323usize,
        id: "9a80a07874f251c8",
        pattern: "[!\\x23-\\x7E\\x80-\\xff]+",
        engine: "Python re",
        url: "https://github.com/aio-libs/aiohttp/blob/eb38b3cad06db0111bcfc637fae5bc6dfaa88ae9/aiohttp/helpers.py#L1131",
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
        index: 5935usize,
        id: "afb8306844bccec7",
        pattern: "[^A-Za-z0-9.-]+",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_vendor/pkg_resources/__init__.py#L1593",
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
        index: 15148usize,
        id: "b1d05f1a08f2d472",
        pattern: "\\D+",
        engine: "Python re",
        url: "https://github.com/ezcafe/raspberry/blob/6358a350b63f8a3b339a001ecd0910be71e98ea6/homeassistant/custom_components/hacs/repositories/plugin.py#L14",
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
        index: 6024usize,
        id: "ee6006215b089e07",
        pattern: "[^\\w\\s-]+",
        engine: "Python re",
        url: "https://github.com/scikit-learn/scikit-learn/blob/a456b324bc68cf86ef4394f36debe83d829fb124/sklearn/datasets/_base.py#L1557",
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
        index: 5785usize,
        id: "482928f3dabc4b5e",
        pattern: "[\\w!#$%&'()*+\\-./:<=>?@\\[\\]^`{|}~]*",
        engine: "Python re",
        url: "https://github.com/pallets/werkzeug/blob/0005c79e09bae5f4cc2bd8ccd468d7dafe24a455/src/werkzeug/http.py#L1365",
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
];
mod measurements {
    use super::*;
    fn setup_native_33174adafadafd10(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_33174ADAFADAFD10,
        GROUP_NAME,
        "count_python_https_w_33174adafadafd10"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_33174adafadafd10)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_33174adafadafd10)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_33174adafadafd10)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_33174adafadafd10)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_33174adafadafd10)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_33174adafadafd10)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_33174adafadafd10)]
    #[bench::zero_run(args = (7usize), setup = setup_native_33174adafadafd10)]
    #[bench::space_run(args = (8usize), setup = setup_native_33174adafadafd10)]
    #[bench::newline_run(args = (9usize), setup = setup_native_33174adafadafd10)]
    #[bench::alternating(args = (10usize), setup = setup_native_33174adafadafd10)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_33174adafadafd10)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_33174adafadafd10)]
    fn native_33174adafadafd10(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_33174adafadafd10"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_33174adafadafd10(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_33174ADAFADAFD10,
        GROUP_NAME,
        "count_rust_https_w_33174adafadafd10"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_33174adafadafd10)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_33174adafadafd10)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_33174adafadafd10)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_33174adafadafd10)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_33174adafadafd10)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_33174adafadafd10)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_33174adafadafd10)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_33174adafadafd10)]
    #[bench::space_run(args = (8usize), setup = setup_rust_33174adafadafd10)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_33174adafadafd10)]
    #[bench::alternating(args = (10usize), setup = setup_rust_33174adafadafd10)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_33174adafadafd10)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_33174adafadafd10)]
    fn rust_33174adafadafd10(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_33174adafadafd10"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_33174adafadafd10(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_33174ADAFADAFD10,
        GROUP_NAME,
        "count_rust_https_w_33174adafadafd10"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_33174adafadafd10)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_33174adafadafd10)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_33174adafadafd10)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_33174adafadafd10)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_33174adafadafd10)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_33174adafadafd10)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_33174adafadafd10)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_33174adafadafd10)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_33174adafadafd10)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_33174adafadafd10)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_33174adafadafd10)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_33174adafadafd10)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_33174adafadafd10)]
    fn reference_33174adafadafd10(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_33174adafadafd10"
        );
        std::hint::black_box(result)
    }
    fn setup_native_64615acaf295bae9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_64615ACAF295BAE9,
        GROUP_NAME,
        "count_python_https_s_64615acaf295bae9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_64615acaf295bae9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_64615acaf295bae9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_64615acaf295bae9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_64615acaf295bae9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_64615acaf295bae9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_64615acaf295bae9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_64615acaf295bae9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_64615acaf295bae9)]
    #[bench::space_run(args = (8usize), setup = setup_native_64615acaf295bae9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_64615acaf295bae9)]
    #[bench::alternating(args = (10usize), setup = setup_native_64615acaf295bae9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_64615acaf295bae9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_64615acaf295bae9)]
    fn native_64615acaf295bae9(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_64615acaf295bae9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_64615acaf295bae9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_64615ACAF295BAE9,
        GROUP_NAME,
        "count_rust_https_s_64615acaf295bae9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_64615acaf295bae9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_64615acaf295bae9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_64615acaf295bae9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_64615acaf295bae9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_64615acaf295bae9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_64615acaf295bae9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_64615acaf295bae9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_64615acaf295bae9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_64615acaf295bae9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_64615acaf295bae9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_64615acaf295bae9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_64615acaf295bae9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_64615acaf295bae9)]
    fn rust_64615acaf295bae9(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_64615acaf295bae9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_64615acaf295bae9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_64615ACAF295BAE9,
        GROUP_NAME,
        "count_rust_https_s_64615acaf295bae9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_64615acaf295bae9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_64615acaf295bae9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_64615acaf295bae9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_64615acaf295bae9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_64615acaf295bae9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_64615acaf295bae9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_64615acaf295bae9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_64615acaf295bae9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_64615acaf295bae9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_64615acaf295bae9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_64615acaf295bae9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_64615acaf295bae9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_64615acaf295bae9)]
    fn reference_64615acaf295bae9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_64615acaf295bae9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9e81fc410f1d9855(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_9E81FC410F1D9855, GROUP_NAME, "count_rust_https_9e81fc410f1d9855")]
    #[bench::empty(args = (0usize), setup = setup_rust_9e81fc410f1d9855)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9e81fc410f1d9855)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9e81fc410f1d9855)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9e81fc410f1d9855)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9e81fc410f1d9855)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9e81fc410f1d9855)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9e81fc410f1d9855)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9e81fc410f1d9855)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9e81fc410f1d9855)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9e81fc410f1d9855)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9e81fc410f1d9855)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9e81fc410f1d9855)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9e81fc410f1d9855)]
    fn rust_9e81fc410f1d9855(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9e81fc410f1d9855"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9e81fc410f1d9855(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9E81FC410F1D9855,
        GROUP_NAME,
        "count_rust_https_9e81fc410f1d9855"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9e81fc410f1d9855)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9e81fc410f1d9855)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9e81fc410f1d9855)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9e81fc410f1d9855)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9e81fc410f1d9855)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9e81fc410f1d9855)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9e81fc410f1d9855)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9e81fc410f1d9855)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9e81fc410f1d9855)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9e81fc410f1d9855)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9e81fc410f1d9855)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9e81fc410f1d9855)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9e81fc410f1d9855)]
    fn reference_9e81fc410f1d9855(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9e81fc410f1d9855"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_36b9196c3239b22e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_36B9196C3239B22E,
        GROUP_NAME,
        "count_rust_literal_charset_literal_qqbb_36b9196c3239b22e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_36b9196c3239b22e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_36b9196c3239b22e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_36b9196c3239b22e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_36b9196c3239b22e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_36b9196c3239b22e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_36b9196c3239b22e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_36b9196c3239b22e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_36b9196c3239b22e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_36b9196c3239b22e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_36b9196c3239b22e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_36b9196c3239b22e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_36b9196c3239b22e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_36b9196c3239b22e)]
    fn rust_36b9196c3239b22e(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_36b9196c3239b22e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_36b9196c3239b22e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_36B9196C3239B22E,
        GROUP_NAME,
        "count_rust_literal_charset_literal_qqbb_36b9196c3239b22e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_36b9196c3239b22e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_36b9196c3239b22e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_36b9196c3239b22e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_36b9196c3239b22e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_36b9196c3239b22e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_36b9196c3239b22e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_36b9196c3239b22e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_36b9196c3239b22e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_36b9196c3239b22e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_36b9196c3239b22e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_36b9196c3239b22e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_36b9196c3239b22e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_36b9196c3239b22e)]
    fn reference_36b9196c3239b22e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_36b9196c3239b22e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bd942f87320537d0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BD942F87320537D0,
        GROUP_NAME,
        "count_python_tgos_tghash_a_za_bd942f87320537d0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bd942f87320537d0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bd942f87320537d0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bd942f87320537d0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bd942f87320537d0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bd942f87320537d0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bd942f87320537d0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bd942f87320537d0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bd942f87320537d0)]
    #[bench::space_run(args = (8usize), setup = setup_native_bd942f87320537d0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bd942f87320537d0)]
    #[bench::alternating(args = (10usize), setup = setup_native_bd942f87320537d0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bd942f87320537d0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bd942f87320537d0)]
    fn native_bd942f87320537d0(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bd942f87320537d0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bd942f87320537d0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BD942F87320537D0,
        GROUP_NAME,
        "count_rust_tgos_tghash_a_za_bd942f87320537d0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bd942f87320537d0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bd942f87320537d0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bd942f87320537d0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bd942f87320537d0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bd942f87320537d0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bd942f87320537d0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bd942f87320537d0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bd942f87320537d0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bd942f87320537d0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bd942f87320537d0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bd942f87320537d0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bd942f87320537d0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bd942f87320537d0)]
    fn rust_bd942f87320537d0(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bd942f87320537d0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bd942f87320537d0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BD942F87320537D0,
        GROUP_NAME,
        "count_rust_tgos_tghash_a_za_bd942f87320537d0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bd942f87320537d0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bd942f87320537d0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bd942f87320537d0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bd942f87320537d0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bd942f87320537d0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bd942f87320537d0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bd942f87320537d0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bd942f87320537d0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bd942f87320537d0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bd942f87320537d0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bd942f87320537d0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bd942f87320537d0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bd942f87320537d0)]
    fn reference_bd942f87320537d0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bd942f87320537d0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_96c99cfd5ea4e930(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_96C99CFD5EA4E930,
        GROUP_NAME,
        "count_rust_memory_encoder_o_proj_96c99cfd5ea4e930"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_96c99cfd5ea4e930)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_96c99cfd5ea4e930)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_96c99cfd5ea4e930)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_96c99cfd5ea4e930)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_96c99cfd5ea4e930)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_96c99cfd5ea4e930)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_96c99cfd5ea4e930)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_96c99cfd5ea4e930)]
    #[bench::space_run(args = (8usize), setup = setup_rust_96c99cfd5ea4e930)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_96c99cfd5ea4e930)]
    #[bench::alternating(args = (10usize), setup = setup_rust_96c99cfd5ea4e930)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_96c99cfd5ea4e930)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_96c99cfd5ea4e930)]
    fn rust_96c99cfd5ea4e930(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_96c99cfd5ea4e930"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_96c99cfd5ea4e930(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_96C99CFD5EA4E930,
        GROUP_NAME,
        "count_rust_memory_encoder_o_proj_96c99cfd5ea4e930"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_96c99cfd5ea4e930)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_96c99cfd5ea4e930)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_96c99cfd5ea4e930)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_96c99cfd5ea4e930)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_96c99cfd5ea4e930)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_96c99cfd5ea4e930)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_96c99cfd5ea4e930)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_96c99cfd5ea4e930)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_96c99cfd5ea4e930)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_96c99cfd5ea4e930)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_96c99cfd5ea4e930)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_96c99cfd5ea4e930)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_96c99cfd5ea4e930)]
    fn reference_96c99cfd5ea4e930(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_96c99cfd5ea4e930"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b0ad045bf3ffe0f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B0AD045BF3FFE0F8,
        GROUP_NAME,
        "count_python_object_pointer_proj_layers_b0ad045bf3ffe0f8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b0ad045bf3ffe0f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b0ad045bf3ffe0f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b0ad045bf3ffe0f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b0ad045bf3ffe0f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b0ad045bf3ffe0f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b0ad045bf3ffe0f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b0ad045bf3ffe0f8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b0ad045bf3ffe0f8)]
    #[bench::space_run(args = (8usize), setup = setup_native_b0ad045bf3ffe0f8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b0ad045bf3ffe0f8)]
    #[bench::alternating(args = (10usize), setup = setup_native_b0ad045bf3ffe0f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b0ad045bf3ffe0f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b0ad045bf3ffe0f8)]
    fn native_b0ad045bf3ffe0f8(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b0ad045bf3ffe0f8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b0ad045bf3ffe0f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B0AD045BF3FFE0F8,
        GROUP_NAME,
        "count_rust_object_pointer_proj_layers_b0ad045bf3ffe0f8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b0ad045bf3ffe0f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b0ad045bf3ffe0f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b0ad045bf3ffe0f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b0ad045bf3ffe0f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b0ad045bf3ffe0f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b0ad045bf3ffe0f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b0ad045bf3ffe0f8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b0ad045bf3ffe0f8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b0ad045bf3ffe0f8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b0ad045bf3ffe0f8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b0ad045bf3ffe0f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b0ad045bf3ffe0f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b0ad045bf3ffe0f8)]
    fn rust_b0ad045bf3ffe0f8(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b0ad045bf3ffe0f8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b0ad045bf3ffe0f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B0AD045BF3FFE0F8,
        GROUP_NAME,
        "count_rust_object_pointer_proj_layers_b0ad045bf3ffe0f8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b0ad045bf3ffe0f8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b0ad045bf3ffe0f8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b0ad045bf3ffe0f8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b0ad045bf3ffe0f8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b0ad045bf3ffe0f8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b0ad045bf3ffe0f8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b0ad045bf3ffe0f8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b0ad045bf3ffe0f8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b0ad045bf3ffe0f8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b0ad045bf3ffe0f8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b0ad045bf3ffe0f8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b0ad045bf3ffe0f8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b0ad045bf3ffe0f8)]
    fn reference_b0ad045bf3ffe0f8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b0ad045bf3ffe0f8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_382e38bffcda587e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_382E38BFFCDA587E,
        GROUP_NAME,
        "count_rust_mlp_experts_d_382e38bffcda587e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_382e38bffcda587e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_382e38bffcda587e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_382e38bffcda587e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_382e38bffcda587e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_382e38bffcda587e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_382e38bffcda587e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_382e38bffcda587e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_382e38bffcda587e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_382e38bffcda587e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_382e38bffcda587e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_382e38bffcda587e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_382e38bffcda587e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_382e38bffcda587e)]
    fn rust_382e38bffcda587e(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_382e38bffcda587e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_382e38bffcda587e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_382E38BFFCDA587E,
        GROUP_NAME,
        "count_rust_mlp_experts_d_382e38bffcda587e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_382e38bffcda587e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_382e38bffcda587e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_382e38bffcda587e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_382e38bffcda587e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_382e38bffcda587e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_382e38bffcda587e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_382e38bffcda587e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_382e38bffcda587e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_382e38bffcda587e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_382e38bffcda587e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_382e38bffcda587e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_382e38bffcda587e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_382e38bffcda587e)]
    fn reference_382e38bffcda587e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_382e38bffcda587e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b02ea4066ab1a69b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B02EA4066AB1A69B,
        GROUP_NAME,
        "count_python_mask_decoder_pred_obj_b02ea4066ab1a69b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b02ea4066ab1a69b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b02ea4066ab1a69b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b02ea4066ab1a69b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b02ea4066ab1a69b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b02ea4066ab1a69b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b02ea4066ab1a69b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b02ea4066ab1a69b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b02ea4066ab1a69b)]
    #[bench::space_run(args = (8usize), setup = setup_native_b02ea4066ab1a69b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b02ea4066ab1a69b)]
    #[bench::alternating(args = (10usize), setup = setup_native_b02ea4066ab1a69b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b02ea4066ab1a69b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b02ea4066ab1a69b)]
    fn native_b02ea4066ab1a69b(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b02ea4066ab1a69b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b02ea4066ab1a69b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B02EA4066AB1A69B,
        GROUP_NAME,
        "count_rust_mask_decoder_pred_obj_b02ea4066ab1a69b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b02ea4066ab1a69b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b02ea4066ab1a69b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b02ea4066ab1a69b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b02ea4066ab1a69b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b02ea4066ab1a69b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b02ea4066ab1a69b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b02ea4066ab1a69b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b02ea4066ab1a69b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b02ea4066ab1a69b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b02ea4066ab1a69b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b02ea4066ab1a69b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b02ea4066ab1a69b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b02ea4066ab1a69b)]
    fn rust_b02ea4066ab1a69b(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b02ea4066ab1a69b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b02ea4066ab1a69b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B02EA4066AB1A69B,
        GROUP_NAME,
        "count_rust_mask_decoder_pred_obj_b02ea4066ab1a69b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b02ea4066ab1a69b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b02ea4066ab1a69b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b02ea4066ab1a69b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b02ea4066ab1a69b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b02ea4066ab1a69b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b02ea4066ab1a69b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b02ea4066ab1a69b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b02ea4066ab1a69b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b02ea4066ab1a69b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b02ea4066ab1a69b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b02ea4066ab1a69b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b02ea4066ab1a69b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b02ea4066ab1a69b)]
    fn reference_b02ea4066ab1a69b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b02ea4066ab1a69b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7a93a9cd2954e8a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7A93A9CD2954E8A0,
        GROUP_NAME,
        "count_python_vision_encoder_neck_convs_7a93a9cd2954e8a0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7a93a9cd2954e8a0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7a93a9cd2954e8a0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7a93a9cd2954e8a0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7a93a9cd2954e8a0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7a93a9cd2954e8a0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7a93a9cd2954e8a0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7a93a9cd2954e8a0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7a93a9cd2954e8a0)]
    #[bench::space_run(args = (8usize), setup = setup_native_7a93a9cd2954e8a0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7a93a9cd2954e8a0)]
    #[bench::alternating(args = (10usize), setup = setup_native_7a93a9cd2954e8a0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7a93a9cd2954e8a0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7a93a9cd2954e8a0)]
    fn native_7a93a9cd2954e8a0(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7a93a9cd2954e8a0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7a93a9cd2954e8a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7A93A9CD2954E8A0,
        GROUP_NAME,
        "count_rust_vision_encoder_neck_convs_7a93a9cd2954e8a0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7a93a9cd2954e8a0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7a93a9cd2954e8a0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7a93a9cd2954e8a0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7a93a9cd2954e8a0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7a93a9cd2954e8a0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7a93a9cd2954e8a0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7a93a9cd2954e8a0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7a93a9cd2954e8a0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7a93a9cd2954e8a0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7a93a9cd2954e8a0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7a93a9cd2954e8a0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7a93a9cd2954e8a0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7a93a9cd2954e8a0)]
    fn rust_7a93a9cd2954e8a0(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7a93a9cd2954e8a0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7a93a9cd2954e8a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7A93A9CD2954E8A0,
        GROUP_NAME,
        "count_rust_vision_encoder_neck_convs_7a93a9cd2954e8a0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7a93a9cd2954e8a0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7a93a9cd2954e8a0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7a93a9cd2954e8a0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7a93a9cd2954e8a0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7a93a9cd2954e8a0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7a93a9cd2954e8a0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7a93a9cd2954e8a0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7a93a9cd2954e8a0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7a93a9cd2954e8a0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7a93a9cd2954e8a0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7a93a9cd2954e8a0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7a93a9cd2954e8a0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7a93a9cd2954e8a0)]
    fn reference_7a93a9cd2954e8a0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7a93a9cd2954e8a0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_54dbb6ce9a1dccda(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_54DBB6CE9A1DCCDA,
        GROUP_NAME,
        "count_python_vision_encoder_backbone_bloc_54dbb6ce9a1dccda"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_54dbb6ce9a1dccda)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_54dbb6ce9a1dccda)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_54dbb6ce9a1dccda)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_54dbb6ce9a1dccda)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_54dbb6ce9a1dccda)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_54dbb6ce9a1dccda)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_54dbb6ce9a1dccda)]
    #[bench::zero_run(args = (7usize), setup = setup_native_54dbb6ce9a1dccda)]
    #[bench::space_run(args = (8usize), setup = setup_native_54dbb6ce9a1dccda)]
    #[bench::newline_run(args = (9usize), setup = setup_native_54dbb6ce9a1dccda)]
    #[bench::alternating(args = (10usize), setup = setup_native_54dbb6ce9a1dccda)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_54dbb6ce9a1dccda)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_54dbb6ce9a1dccda)]
    fn native_54dbb6ce9a1dccda(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_54dbb6ce9a1dccda"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_54dbb6ce9a1dccda(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_54DBB6CE9A1DCCDA,
        GROUP_NAME,
        "count_rust_vision_encoder_backbone_bloc_54dbb6ce9a1dccda"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_54dbb6ce9a1dccda)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_54dbb6ce9a1dccda)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_54dbb6ce9a1dccda)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_54dbb6ce9a1dccda)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_54dbb6ce9a1dccda)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_54dbb6ce9a1dccda)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_54dbb6ce9a1dccda)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_54dbb6ce9a1dccda)]
    #[bench::space_run(args = (8usize), setup = setup_rust_54dbb6ce9a1dccda)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_54dbb6ce9a1dccda)]
    #[bench::alternating(args = (10usize), setup = setup_rust_54dbb6ce9a1dccda)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_54dbb6ce9a1dccda)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_54dbb6ce9a1dccda)]
    fn rust_54dbb6ce9a1dccda(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_54dbb6ce9a1dccda"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_54dbb6ce9a1dccda(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_54DBB6CE9A1DCCDA,
        GROUP_NAME,
        "count_rust_vision_encoder_backbone_bloc_54dbb6ce9a1dccda"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_54dbb6ce9a1dccda)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_54dbb6ce9a1dccda)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_54dbb6ce9a1dccda)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_54dbb6ce9a1dccda)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_54dbb6ce9a1dccda)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_54dbb6ce9a1dccda)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_54dbb6ce9a1dccda)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_54dbb6ce9a1dccda)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_54dbb6ce9a1dccda)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_54dbb6ce9a1dccda)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_54dbb6ce9a1dccda)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_54dbb6ce9a1dccda)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_54dbb6ce9a1dccda)]
    fn reference_54dbb6ce9a1dccda(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_54dbb6ce9a1dccda"
        );
        std::hint::black_box(result)
    }
    fn setup_native_820492e620e7cb28(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_820492E620E7CB28,
        GROUP_NAME,
        "count_python_mask_decoder_transformer_lay_820492e620e7cb28"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_820492e620e7cb28)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_820492e620e7cb28)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_820492e620e7cb28)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_820492e620e7cb28)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_820492e620e7cb28)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_820492e620e7cb28)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_820492e620e7cb28)]
    #[bench::zero_run(args = (7usize), setup = setup_native_820492e620e7cb28)]
    #[bench::space_run(args = (8usize), setup = setup_native_820492e620e7cb28)]
    #[bench::newline_run(args = (9usize), setup = setup_native_820492e620e7cb28)]
    #[bench::alternating(args = (10usize), setup = setup_native_820492e620e7cb28)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_820492e620e7cb28)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_820492e620e7cb28)]
    fn native_820492e620e7cb28(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_820492e620e7cb28"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_820492e620e7cb28(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_820492E620E7CB28,
        GROUP_NAME,
        "count_rust_mask_decoder_transformer_lay_820492e620e7cb28"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_820492e620e7cb28)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_820492e620e7cb28)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_820492e620e7cb28)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_820492e620e7cb28)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_820492e620e7cb28)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_820492e620e7cb28)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_820492e620e7cb28)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_820492e620e7cb28)]
    #[bench::space_run(args = (8usize), setup = setup_rust_820492e620e7cb28)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_820492e620e7cb28)]
    #[bench::alternating(args = (10usize), setup = setup_rust_820492e620e7cb28)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_820492e620e7cb28)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_820492e620e7cb28)]
    fn rust_820492e620e7cb28(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_820492e620e7cb28"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_820492e620e7cb28(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_820492E620E7CB28,
        GROUP_NAME,
        "count_rust_mask_decoder_transformer_lay_820492e620e7cb28"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_820492e620e7cb28)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_820492e620e7cb28)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_820492e620e7cb28)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_820492e620e7cb28)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_820492e620e7cb28)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_820492e620e7cb28)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_820492e620e7cb28)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_820492e620e7cb28)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_820492e620e7cb28)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_820492e620e7cb28)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_820492e620e7cb28)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_820492e620e7cb28)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_820492e620e7cb28)]
    fn reference_820492e620e7cb28(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_820492e620e7cb28"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f9e35f5d733169d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F9E35F5D733169D9,
        GROUP_NAME,
        "count_rust_0_9_0_9_f9e35f5d733169d9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f9e35f5d733169d9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f9e35f5d733169d9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f9e35f5d733169d9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f9e35f5d733169d9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f9e35f5d733169d9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f9e35f5d733169d9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f9e35f5d733169d9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f9e35f5d733169d9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f9e35f5d733169d9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f9e35f5d733169d9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f9e35f5d733169d9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f9e35f5d733169d9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f9e35f5d733169d9)]
    fn rust_f9e35f5d733169d9(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f9e35f5d733169d9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f9e35f5d733169d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F9E35F5D733169D9,
        GROUP_NAME,
        "count_rust_0_9_0_9_f9e35f5d733169d9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f9e35f5d733169d9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f9e35f5d733169d9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f9e35f5d733169d9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f9e35f5d733169d9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f9e35f5d733169d9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f9e35f5d733169d9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f9e35f5d733169d9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f9e35f5d733169d9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f9e35f5d733169d9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f9e35f5d733169d9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f9e35f5d733169d9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f9e35f5d733169d9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f9e35f5d733169d9)]
    fn reference_f9e35f5d733169d9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f9e35f5d733169d9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9c203d2a018da54f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9C203D2A018DA54F,
        GROUP_NAME,
        "count_rust_summary_outside_diff_range_9c203d2a018da54f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9c203d2a018da54f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9c203d2a018da54f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9c203d2a018da54f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9c203d2a018da54f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9c203d2a018da54f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9c203d2a018da54f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9c203d2a018da54f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9c203d2a018da54f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9c203d2a018da54f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9c203d2a018da54f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9c203d2a018da54f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9c203d2a018da54f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9c203d2a018da54f)]
    fn rust_9c203d2a018da54f(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9c203d2a018da54f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9c203d2a018da54f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9C203D2A018DA54F,
        GROUP_NAME,
        "count_rust_summary_outside_diff_range_9c203d2a018da54f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9c203d2a018da54f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9c203d2a018da54f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9c203d2a018da54f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9c203d2a018da54f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9c203d2a018da54f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9c203d2a018da54f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9c203d2a018da54f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9c203d2a018da54f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9c203d2a018da54f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9c203d2a018da54f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9c203d2a018da54f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9c203d2a018da54f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9c203d2a018da54f)]
    fn reference_9c203d2a018da54f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9c203d2a018da54f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f7714f7d1ac42061(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F7714F7D1AC42061,
        GROUP_NAME,
        "count_rust_summary_nitpick_comments_d_f7714f7d1ac42061"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f7714f7d1ac42061)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f7714f7d1ac42061)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f7714f7d1ac42061)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f7714f7d1ac42061)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f7714f7d1ac42061)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f7714f7d1ac42061)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f7714f7d1ac42061)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f7714f7d1ac42061)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f7714f7d1ac42061)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f7714f7d1ac42061)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f7714f7d1ac42061)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f7714f7d1ac42061)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f7714f7d1ac42061)]
    fn rust_f7714f7d1ac42061(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f7714f7d1ac42061"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f7714f7d1ac42061(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F7714F7D1AC42061,
        GROUP_NAME,
        "count_rust_summary_nitpick_comments_d_f7714f7d1ac42061"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f7714f7d1ac42061)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f7714f7d1ac42061)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f7714f7d1ac42061)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f7714f7d1ac42061)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f7714f7d1ac42061)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f7714f7d1ac42061)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f7714f7d1ac42061)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f7714f7d1ac42061)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f7714f7d1ac42061)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f7714f7d1ac42061)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f7714f7d1ac42061)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f7714f7d1ac42061)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f7714f7d1ac42061)]
    fn reference_f7714f7d1ac42061(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f7714f7d1ac42061"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ad0f67a078161b20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AD0F67A078161B20,
        GROUP_NAME,
        "count_python_u20b9_s_d_ad0f67a078161b20"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ad0f67a078161b20)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ad0f67a078161b20)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ad0f67a078161b20)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ad0f67a078161b20)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ad0f67a078161b20)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ad0f67a078161b20)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ad0f67a078161b20)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ad0f67a078161b20)]
    #[bench::space_run(args = (8usize), setup = setup_native_ad0f67a078161b20)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ad0f67a078161b20)]
    #[bench::alternating(args = (10usize), setup = setup_native_ad0f67a078161b20)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ad0f67a078161b20)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ad0f67a078161b20)]
    fn native_ad0f67a078161b20(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ad0f67a078161b20"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ad0f67a078161b20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AD0F67A078161B20,
        GROUP_NAME,
        "count_rust_u20b9_s_d_ad0f67a078161b20"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ad0f67a078161b20)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ad0f67a078161b20)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ad0f67a078161b20)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ad0f67a078161b20)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ad0f67a078161b20)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ad0f67a078161b20)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ad0f67a078161b20)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ad0f67a078161b20)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ad0f67a078161b20)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ad0f67a078161b20)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ad0f67a078161b20)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ad0f67a078161b20)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ad0f67a078161b20)]
    fn rust_ad0f67a078161b20(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ad0f67a078161b20"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ad0f67a078161b20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AD0F67A078161B20,
        GROUP_NAME,
        "count_rust_u20b9_s_d_ad0f67a078161b20"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ad0f67a078161b20)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ad0f67a078161b20)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ad0f67a078161b20)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ad0f67a078161b20)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ad0f67a078161b20)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ad0f67a078161b20)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ad0f67a078161b20)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ad0f67a078161b20)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ad0f67a078161b20)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ad0f67a078161b20)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ad0f67a078161b20)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ad0f67a078161b20)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ad0f67a078161b20)]
    fn reference_ad0f67a078161b20(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ad0f67a078161b20"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_154d3884a831db5c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_154D3884A831DB5C,
        GROUP_NAME,
        "count_rust_a_za_z0_9_154d3884a831db5c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_154d3884a831db5c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_154d3884a831db5c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_154d3884a831db5c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_154d3884a831db5c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_154d3884a831db5c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_154d3884a831db5c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_154d3884a831db5c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_154d3884a831db5c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_154d3884a831db5c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_154d3884a831db5c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_154d3884a831db5c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_154d3884a831db5c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_154d3884a831db5c)]
    fn rust_154d3884a831db5c(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_154d3884a831db5c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_154d3884a831db5c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_154D3884A831DB5C,
        GROUP_NAME,
        "count_rust_a_za_z0_9_154d3884a831db5c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_154d3884a831db5c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_154d3884a831db5c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_154d3884a831db5c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_154d3884a831db5c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_154d3884a831db5c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_154d3884a831db5c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_154d3884a831db5c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_154d3884a831db5c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_154d3884a831db5c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_154d3884a831db5c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_154d3884a831db5c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_154d3884a831db5c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_154d3884a831db5c)]
    fn reference_154d3884a831db5c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_154d3884a831db5c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_164db854ae3ec179(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_164DB854AE3EC179,
        GROUP_NAME,
        "count_rust_a_za_z0_9_164db854ae3ec179"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_164db854ae3ec179)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_164db854ae3ec179)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_164db854ae3ec179)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_164db854ae3ec179)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_164db854ae3ec179)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_164db854ae3ec179)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_164db854ae3ec179)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_164db854ae3ec179)]
    #[bench::space_run(args = (8usize), setup = setup_rust_164db854ae3ec179)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_164db854ae3ec179)]
    #[bench::alternating(args = (10usize), setup = setup_rust_164db854ae3ec179)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_164db854ae3ec179)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_164db854ae3ec179)]
    fn rust_164db854ae3ec179(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_164db854ae3ec179"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_164db854ae3ec179(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_164DB854AE3EC179,
        GROUP_NAME,
        "count_rust_a_za_z0_9_164db854ae3ec179"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_164db854ae3ec179)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_164db854ae3ec179)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_164db854ae3ec179)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_164db854ae3ec179)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_164db854ae3ec179)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_164db854ae3ec179)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_164db854ae3ec179)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_164db854ae3ec179)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_164db854ae3ec179)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_164db854ae3ec179)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_164db854ae3ec179)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_164db854ae3ec179)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_164db854ae3ec179)]
    fn reference_164db854ae3ec179(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_164db854ae3ec179"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_200f60a536a68543(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_200F60A536A68543, GROUP_NAME, "count_rust_t_n_200f60a536a68543")]
    #[bench::empty(args = (0usize), setup = setup_rust_200f60a536a68543)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_200f60a536a68543)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_200f60a536a68543)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_200f60a536a68543)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_200f60a536a68543)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_200f60a536a68543)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_200f60a536a68543)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_200f60a536a68543)]
    #[bench::space_run(args = (8usize), setup = setup_rust_200f60a536a68543)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_200f60a536a68543)]
    #[bench::alternating(args = (10usize), setup = setup_rust_200f60a536a68543)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_200f60a536a68543)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_200f60a536a68543)]
    fn rust_200f60a536a68543(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_200f60a536a68543"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_200f60a536a68543(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_200F60A536A68543,
        GROUP_NAME,
        "count_rust_t_n_200f60a536a68543"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_200f60a536a68543)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_200f60a536a68543)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_200f60a536a68543)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_200f60a536a68543)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_200f60a536a68543)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_200f60a536a68543)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_200f60a536a68543)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_200f60a536a68543)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_200f60a536a68543)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_200f60a536a68543)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_200f60a536a68543)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_200f60a536a68543)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_200f60a536a68543)]
    fn reference_200f60a536a68543(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_200f60a536a68543"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_249b14e8d424911b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_249B14E8D424911B,
        GROUP_NAME,
        "count_rust_a_z0_9_249b14e8d424911b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_249b14e8d424911b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_249b14e8d424911b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_249b14e8d424911b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_249b14e8d424911b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_249b14e8d424911b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_249b14e8d424911b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_249b14e8d424911b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_249b14e8d424911b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_249b14e8d424911b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_249b14e8d424911b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_249b14e8d424911b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_249b14e8d424911b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_249b14e8d424911b)]
    fn rust_249b14e8d424911b(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_249b14e8d424911b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_249b14e8d424911b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_249B14E8D424911B,
        GROUP_NAME,
        "count_rust_a_z0_9_249b14e8d424911b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_249b14e8d424911b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_249b14e8d424911b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_249b14e8d424911b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_249b14e8d424911b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_249b14e8d424911b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_249b14e8d424911b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_249b14e8d424911b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_249b14e8d424911b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_249b14e8d424911b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_249b14e8d424911b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_249b14e8d424911b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_249b14e8d424911b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_249b14e8d424911b)]
    fn reference_249b14e8d424911b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_249b14e8d424911b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4793edea741db311(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4793EDEA741DB311,
        GROUP_NAME,
        "count_python_w_s_4793edea741db311"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4793edea741db311)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4793edea741db311)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4793edea741db311)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4793edea741db311)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4793edea741db311)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4793edea741db311)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4793edea741db311)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4793edea741db311)]
    #[bench::space_run(args = (8usize), setup = setup_native_4793edea741db311)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4793edea741db311)]
    #[bench::alternating(args = (10usize), setup = setup_native_4793edea741db311)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4793edea741db311)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4793edea741db311)]
    fn native_4793edea741db311(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4793edea741db311"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4793edea741db311(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_4793EDEA741DB311, GROUP_NAME, "count_rust_w_s_4793edea741db311")]
    #[bench::empty(args = (0usize), setup = setup_rust_4793edea741db311)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4793edea741db311)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4793edea741db311)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4793edea741db311)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4793edea741db311)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4793edea741db311)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4793edea741db311)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4793edea741db311)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4793edea741db311)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4793edea741db311)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4793edea741db311)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4793edea741db311)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4793edea741db311)]
    fn rust_4793edea741db311(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4793edea741db311"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4793edea741db311(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4793EDEA741DB311,
        GROUP_NAME,
        "count_rust_w_s_4793edea741db311"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4793edea741db311)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4793edea741db311)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4793edea741db311)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4793edea741db311)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4793edea741db311)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4793edea741db311)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4793edea741db311)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4793edea741db311)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4793edea741db311)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4793edea741db311)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4793edea741db311)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4793edea741db311)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4793edea741db311)]
    fn reference_4793edea741db311(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4793edea741db311"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_508e699876971792(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_508E699876971792,
        GROUP_NAME,
        "count_rust_a_z0_9_508e699876971792"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_508e699876971792)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_508e699876971792)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_508e699876971792)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_508e699876971792)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_508e699876971792)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_508e699876971792)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_508e699876971792)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_508e699876971792)]
    #[bench::space_run(args = (8usize), setup = setup_rust_508e699876971792)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_508e699876971792)]
    #[bench::alternating(args = (10usize), setup = setup_rust_508e699876971792)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_508e699876971792)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_508e699876971792)]
    fn rust_508e699876971792(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_508e699876971792"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_508e699876971792(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_508E699876971792,
        GROUP_NAME,
        "count_rust_a_z0_9_508e699876971792"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_508e699876971792)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_508e699876971792)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_508e699876971792)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_508e699876971792)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_508e699876971792)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_508e699876971792)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_508e699876971792)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_508e699876971792)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_508e699876971792)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_508e699876971792)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_508e699876971792)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_508e699876971792)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_508e699876971792)]
    fn reference_508e699876971792(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_508e699876971792"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6e08172e0432ada8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6E08172E0432ADA8, GROUP_NAME, "count_rust_n_6e08172e0432ada8")]
    #[bench::empty(args = (0usize), setup = setup_rust_6e08172e0432ada8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6e08172e0432ada8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6e08172e0432ada8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6e08172e0432ada8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6e08172e0432ada8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6e08172e0432ada8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6e08172e0432ada8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6e08172e0432ada8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6e08172e0432ada8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6e08172e0432ada8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6e08172e0432ada8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6e08172e0432ada8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6e08172e0432ada8)]
    fn rust_6e08172e0432ada8(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6e08172e0432ada8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6e08172e0432ada8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6E08172E0432ADA8,
        GROUP_NAME,
        "count_rust_n_6e08172e0432ada8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6e08172e0432ada8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6e08172e0432ada8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6e08172e0432ada8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6e08172e0432ada8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6e08172e0432ada8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6e08172e0432ada8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6e08172e0432ada8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6e08172e0432ada8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6e08172e0432ada8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6e08172e0432ada8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6e08172e0432ada8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6e08172e0432ada8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6e08172e0432ada8)]
    fn reference_6e08172e0432ada8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6e08172e0432ada8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_87943dc093a5f2c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_87943DC093A5F2C7, GROUP_NAME, "count_python_w_87943dc093a5f2c7")]
    #[bench::empty(args = (0usize), setup = setup_native_87943dc093a5f2c7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_87943dc093a5f2c7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_87943dc093a5f2c7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_87943dc093a5f2c7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_87943dc093a5f2c7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_87943dc093a5f2c7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_87943dc093a5f2c7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_87943dc093a5f2c7)]
    #[bench::space_run(args = (8usize), setup = setup_native_87943dc093a5f2c7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_87943dc093a5f2c7)]
    #[bench::alternating(args = (10usize), setup = setup_native_87943dc093a5f2c7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_87943dc093a5f2c7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_87943dc093a5f2c7)]
    fn native_87943dc093a5f2c7(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_87943dc093a5f2c7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_87943dc093a5f2c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_87943DC093A5F2C7, GROUP_NAME, "count_rust_w_87943dc093a5f2c7")]
    #[bench::empty(args = (0usize), setup = setup_rust_87943dc093a5f2c7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_87943dc093a5f2c7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_87943dc093a5f2c7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_87943dc093a5f2c7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_87943dc093a5f2c7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_87943dc093a5f2c7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_87943dc093a5f2c7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_87943dc093a5f2c7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_87943dc093a5f2c7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_87943dc093a5f2c7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_87943dc093a5f2c7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_87943dc093a5f2c7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_87943dc093a5f2c7)]
    fn rust_87943dc093a5f2c7(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_87943dc093a5f2c7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_87943dc093a5f2c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_87943DC093A5F2C7,
        GROUP_NAME,
        "count_rust_w_87943dc093a5f2c7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_87943dc093a5f2c7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_87943dc093a5f2c7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_87943dc093a5f2c7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_87943dc093a5f2c7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_87943dc093a5f2c7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_87943dc093a5f2c7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_87943dc093a5f2c7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_87943dc093a5f2c7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_87943dc093a5f2c7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_87943dc093a5f2c7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_87943dc093a5f2c7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_87943dc093a5f2c7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_87943dc093a5f2c7)]
    fn reference_87943dc093a5f2c7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_87943dc093a5f2c7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9a80a07874f251c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9A80A07874F251C8,
        GROUP_NAME,
        "count_rust_x23_x7e_x80_xff_9a80a07874f251c8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9a80a07874f251c8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9a80a07874f251c8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9a80a07874f251c8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9a80a07874f251c8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9a80a07874f251c8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9a80a07874f251c8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9a80a07874f251c8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9a80a07874f251c8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9a80a07874f251c8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9a80a07874f251c8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9a80a07874f251c8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9a80a07874f251c8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9a80a07874f251c8)]
    fn rust_9a80a07874f251c8(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9a80a07874f251c8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9a80a07874f251c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9A80A07874F251C8,
        GROUP_NAME,
        "count_rust_x23_x7e_x80_xff_9a80a07874f251c8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9a80a07874f251c8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9a80a07874f251c8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9a80a07874f251c8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9a80a07874f251c8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9a80a07874f251c8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9a80a07874f251c8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9a80a07874f251c8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9a80a07874f251c8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9a80a07874f251c8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9a80a07874f251c8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9a80a07874f251c8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9a80a07874f251c8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9a80a07874f251c8)]
    fn reference_9a80a07874f251c8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9a80a07874f251c8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_afb8306844bccec7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AFB8306844BCCEC7,
        GROUP_NAME,
        "count_rust_a_za_z0_9_afb8306844bccec7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_afb8306844bccec7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_afb8306844bccec7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_afb8306844bccec7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_afb8306844bccec7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_afb8306844bccec7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_afb8306844bccec7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_afb8306844bccec7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_afb8306844bccec7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_afb8306844bccec7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_afb8306844bccec7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_afb8306844bccec7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_afb8306844bccec7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_afb8306844bccec7)]
    fn rust_afb8306844bccec7(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_afb8306844bccec7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_afb8306844bccec7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AFB8306844BCCEC7,
        GROUP_NAME,
        "count_rust_a_za_z0_9_afb8306844bccec7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_afb8306844bccec7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_afb8306844bccec7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_afb8306844bccec7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_afb8306844bccec7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_afb8306844bccec7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_afb8306844bccec7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_afb8306844bccec7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_afb8306844bccec7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_afb8306844bccec7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_afb8306844bccec7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_afb8306844bccec7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_afb8306844bccec7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_afb8306844bccec7)]
    fn reference_afb8306844bccec7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_afb8306844bccec7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b1d05f1a08f2d472(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B1D05F1A08F2D472, GROUP_NAME, "count_rust_d_b1d05f1a08f2d472")]
    #[bench::empty(args = (0usize), setup = setup_rust_b1d05f1a08f2d472)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b1d05f1a08f2d472)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b1d05f1a08f2d472)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b1d05f1a08f2d472)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b1d05f1a08f2d472)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b1d05f1a08f2d472)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b1d05f1a08f2d472)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b1d05f1a08f2d472)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b1d05f1a08f2d472)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b1d05f1a08f2d472)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b1d05f1a08f2d472)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b1d05f1a08f2d472)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b1d05f1a08f2d472)]
    fn rust_b1d05f1a08f2d472(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b1d05f1a08f2d472"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b1d05f1a08f2d472(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B1D05F1A08F2D472,
        GROUP_NAME,
        "count_rust_d_b1d05f1a08f2d472"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b1d05f1a08f2d472)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b1d05f1a08f2d472)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b1d05f1a08f2d472)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b1d05f1a08f2d472)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b1d05f1a08f2d472)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b1d05f1a08f2d472)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b1d05f1a08f2d472)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b1d05f1a08f2d472)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b1d05f1a08f2d472)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b1d05f1a08f2d472)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b1d05f1a08f2d472)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b1d05f1a08f2d472)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b1d05f1a08f2d472)]
    fn reference_b1d05f1a08f2d472(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b1d05f1a08f2d472"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ee6006215b089e07(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EE6006215B089E07,
        GROUP_NAME,
        "count_python_w_s_ee6006215b089e07"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ee6006215b089e07)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ee6006215b089e07)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ee6006215b089e07)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ee6006215b089e07)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ee6006215b089e07)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ee6006215b089e07)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ee6006215b089e07)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ee6006215b089e07)]
    #[bench::space_run(args = (8usize), setup = setup_native_ee6006215b089e07)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ee6006215b089e07)]
    #[bench::alternating(args = (10usize), setup = setup_native_ee6006215b089e07)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ee6006215b089e07)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ee6006215b089e07)]
    fn native_ee6006215b089e07(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ee6006215b089e07"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ee6006215b089e07(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_EE6006215B089E07, GROUP_NAME, "count_rust_w_s_ee6006215b089e07")]
    #[bench::empty(args = (0usize), setup = setup_rust_ee6006215b089e07)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ee6006215b089e07)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ee6006215b089e07)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ee6006215b089e07)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ee6006215b089e07)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ee6006215b089e07)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ee6006215b089e07)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ee6006215b089e07)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ee6006215b089e07)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ee6006215b089e07)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ee6006215b089e07)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ee6006215b089e07)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ee6006215b089e07)]
    fn rust_ee6006215b089e07(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ee6006215b089e07"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ee6006215b089e07(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EE6006215B089E07,
        GROUP_NAME,
        "count_rust_w_s_ee6006215b089e07"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ee6006215b089e07)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ee6006215b089e07)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ee6006215b089e07)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ee6006215b089e07)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ee6006215b089e07)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ee6006215b089e07)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ee6006215b089e07)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ee6006215b089e07)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ee6006215b089e07)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ee6006215b089e07)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ee6006215b089e07)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ee6006215b089e07)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ee6006215b089e07)]
    fn reference_ee6006215b089e07(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ee6006215b089e07"
        );
        std::hint::black_box(result)
    }
    fn setup_native_482928f3dabc4b5e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_482928F3DABC4B5E, GROUP_NAME, "count_python_w_482928f3dabc4b5e")]
    #[bench::empty(args = (0usize), setup = setup_native_482928f3dabc4b5e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_482928f3dabc4b5e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_482928f3dabc4b5e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_482928f3dabc4b5e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_482928f3dabc4b5e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_482928f3dabc4b5e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_482928f3dabc4b5e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_482928f3dabc4b5e)]
    #[bench::space_run(args = (8usize), setup = setup_native_482928f3dabc4b5e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_482928f3dabc4b5e)]
    #[bench::alternating(args = (10usize), setup = setup_native_482928f3dabc4b5e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_482928f3dabc4b5e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_482928f3dabc4b5e)]
    fn native_482928f3dabc4b5e(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_482928f3dabc4b5e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_482928f3dabc4b5e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_482928F3DABC4B5E, GROUP_NAME, "count_rust_w_482928f3dabc4b5e")]
    #[bench::empty(args = (0usize), setup = setup_rust_482928f3dabc4b5e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_482928f3dabc4b5e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_482928f3dabc4b5e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_482928f3dabc4b5e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_482928f3dabc4b5e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_482928f3dabc4b5e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_482928f3dabc4b5e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_482928f3dabc4b5e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_482928f3dabc4b5e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_482928f3dabc4b5e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_482928f3dabc4b5e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_482928f3dabc4b5e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_482928f3dabc4b5e)]
    fn rust_482928f3dabc4b5e(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_482928f3dabc4b5e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_482928f3dabc4b5e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_482928F3DABC4B5E,
        GROUP_NAME,
        "count_rust_w_482928f3dabc4b5e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_482928f3dabc4b5e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_482928f3dabc4b5e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_482928f3dabc4b5e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_482928f3dabc4b5e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_482928f3dabc4b5e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_482928f3dabc4b5e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_482928f3dabc4b5e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_482928f3dabc4b5e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_482928f3dabc4b5e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_482928f3dabc4b5e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_482928f3dabc4b5e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_482928f3dabc4b5e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_482928f3dabc4b5e)]
    fn reference_482928f3dabc4b5e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_482928f3dabc4b5e"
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
                criterion::BenchmarkId::new(NATIVE_33174ADAFADAFD10.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_33174adafadafd10(regime);
                    bencher.iter(|| native_33174adafadafd10(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_33174ADAFADAFD10.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_33174adafadafd10(regime);
                    bencher.iter(|| rust_33174adafadafd10(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_33174ADAFADAFD10.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_33174adafadafd10(regime);
                    bencher.iter(|| reference_33174adafadafd10(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_64615ACAF295BAE9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_64615acaf295bae9(regime);
                    bencher.iter(|| native_64615acaf295bae9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_64615ACAF295BAE9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_64615acaf295bae9(regime);
                    bencher.iter(|| rust_64615acaf295bae9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_64615ACAF295BAE9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_64615acaf295bae9(regime);
                    bencher.iter(|| reference_64615acaf295bae9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9E81FC410F1D9855.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9e81fc410f1d9855(regime);
                    bencher.iter(|| rust_9e81fc410f1d9855(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9E81FC410F1D9855.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9e81fc410f1d9855(regime);
                    bencher.iter(|| reference_9e81fc410f1d9855(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_36B9196C3239B22E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_36b9196c3239b22e(regime);
                    bencher.iter(|| rust_36b9196c3239b22e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_36B9196C3239B22E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_36b9196c3239b22e(regime);
                    bencher.iter(|| reference_36b9196c3239b22e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BD942F87320537D0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bd942f87320537d0(regime);
                    bencher.iter(|| native_bd942f87320537d0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BD942F87320537D0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bd942f87320537d0(regime);
                    bencher.iter(|| rust_bd942f87320537d0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BD942F87320537D0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bd942f87320537d0(regime);
                    bencher.iter(|| reference_bd942f87320537d0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_96C99CFD5EA4E930.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_96c99cfd5ea4e930(regime);
                    bencher.iter(|| rust_96c99cfd5ea4e930(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_96C99CFD5EA4E930.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_96c99cfd5ea4e930(regime);
                    bencher.iter(|| reference_96c99cfd5ea4e930(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B0AD045BF3FFE0F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b0ad045bf3ffe0f8(regime);
                    bencher.iter(|| native_b0ad045bf3ffe0f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B0AD045BF3FFE0F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b0ad045bf3ffe0f8(regime);
                    bencher.iter(|| rust_b0ad045bf3ffe0f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B0AD045BF3FFE0F8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b0ad045bf3ffe0f8(regime);
                    bencher.iter(|| reference_b0ad045bf3ffe0f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_382E38BFFCDA587E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_382e38bffcda587e(regime);
                    bencher.iter(|| rust_382e38bffcda587e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_382E38BFFCDA587E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_382e38bffcda587e(regime);
                    bencher.iter(|| reference_382e38bffcda587e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B02EA4066AB1A69B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b02ea4066ab1a69b(regime);
                    bencher.iter(|| native_b02ea4066ab1a69b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B02EA4066AB1A69B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b02ea4066ab1a69b(regime);
                    bencher.iter(|| rust_b02ea4066ab1a69b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B02EA4066AB1A69B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b02ea4066ab1a69b(regime);
                    bencher.iter(|| reference_b02ea4066ab1a69b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7A93A9CD2954E8A0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7a93a9cd2954e8a0(regime);
                    bencher.iter(|| native_7a93a9cd2954e8a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7A93A9CD2954E8A0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7a93a9cd2954e8a0(regime);
                    bencher.iter(|| rust_7a93a9cd2954e8a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7A93A9CD2954E8A0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7a93a9cd2954e8a0(regime);
                    bencher.iter(|| reference_7a93a9cd2954e8a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_54DBB6CE9A1DCCDA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_54dbb6ce9a1dccda(regime);
                    bencher.iter(|| native_54dbb6ce9a1dccda(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_54DBB6CE9A1DCCDA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_54dbb6ce9a1dccda(regime);
                    bencher.iter(|| rust_54dbb6ce9a1dccda(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_54DBB6CE9A1DCCDA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_54dbb6ce9a1dccda(regime);
                    bencher.iter(|| reference_54dbb6ce9a1dccda(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_820492E620E7CB28.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_820492e620e7cb28(regime);
                    bencher.iter(|| native_820492e620e7cb28(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_820492E620E7CB28.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_820492e620e7cb28(regime);
                    bencher.iter(|| rust_820492e620e7cb28(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_820492E620E7CB28.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_820492e620e7cb28(regime);
                    bencher.iter(|| reference_820492e620e7cb28(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F9E35F5D733169D9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f9e35f5d733169d9(regime);
                    bencher.iter(|| rust_f9e35f5d733169d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F9E35F5D733169D9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f9e35f5d733169d9(regime);
                    bencher.iter(|| reference_f9e35f5d733169d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9C203D2A018DA54F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9c203d2a018da54f(regime);
                    bencher.iter(|| rust_9c203d2a018da54f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9C203D2A018DA54F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9c203d2a018da54f(regime);
                    bencher.iter(|| reference_9c203d2a018da54f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F7714F7D1AC42061.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f7714f7d1ac42061(regime);
                    bencher.iter(|| rust_f7714f7d1ac42061(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F7714F7D1AC42061.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f7714f7d1ac42061(regime);
                    bencher.iter(|| reference_f7714f7d1ac42061(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AD0F67A078161B20.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ad0f67a078161b20(regime);
                    bencher.iter(|| native_ad0f67a078161b20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AD0F67A078161B20.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ad0f67a078161b20(regime);
                    bencher.iter(|| rust_ad0f67a078161b20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AD0F67A078161B20.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ad0f67a078161b20(regime);
                    bencher.iter(|| reference_ad0f67a078161b20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_154D3884A831DB5C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_154d3884a831db5c(regime);
                    bencher.iter(|| rust_154d3884a831db5c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_154D3884A831DB5C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_154d3884a831db5c(regime);
                    bencher.iter(|| reference_154d3884a831db5c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_164DB854AE3EC179.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_164db854ae3ec179(regime);
                    bencher.iter(|| rust_164db854ae3ec179(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_164DB854AE3EC179.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_164db854ae3ec179(regime);
                    bencher.iter(|| reference_164db854ae3ec179(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_200F60A536A68543.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_200f60a536a68543(regime);
                    bencher.iter(|| rust_200f60a536a68543(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_200F60A536A68543.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_200f60a536a68543(regime);
                    bencher.iter(|| reference_200f60a536a68543(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_249B14E8D424911B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_249b14e8d424911b(regime);
                    bencher.iter(|| rust_249b14e8d424911b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_249B14E8D424911B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_249b14e8d424911b(regime);
                    bencher.iter(|| reference_249b14e8d424911b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4793EDEA741DB311.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4793edea741db311(regime);
                    bencher.iter(|| native_4793edea741db311(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4793EDEA741DB311.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4793edea741db311(regime);
                    bencher.iter(|| rust_4793edea741db311(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4793EDEA741DB311.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4793edea741db311(regime);
                    bencher.iter(|| reference_4793edea741db311(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_508E699876971792.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_508e699876971792(regime);
                    bencher.iter(|| rust_508e699876971792(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_508E699876971792.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_508e699876971792(regime);
                    bencher.iter(|| reference_508e699876971792(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6E08172E0432ADA8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6e08172e0432ada8(regime);
                    bencher.iter(|| rust_6e08172e0432ada8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6E08172E0432ADA8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6e08172e0432ada8(regime);
                    bencher.iter(|| reference_6e08172e0432ada8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_87943DC093A5F2C7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_87943dc093a5f2c7(regime);
                    bencher.iter(|| native_87943dc093a5f2c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_87943DC093A5F2C7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_87943dc093a5f2c7(regime);
                    bencher.iter(|| rust_87943dc093a5f2c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_87943DC093A5F2C7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_87943dc093a5f2c7(regime);
                    bencher.iter(|| reference_87943dc093a5f2c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9A80A07874F251C8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9a80a07874f251c8(regime);
                    bencher.iter(|| rust_9a80a07874f251c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9A80A07874F251C8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9a80a07874f251c8(regime);
                    bencher.iter(|| reference_9a80a07874f251c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AFB8306844BCCEC7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_afb8306844bccec7(regime);
                    bencher.iter(|| rust_afb8306844bccec7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AFB8306844BCCEC7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_afb8306844bccec7(regime);
                    bencher.iter(|| reference_afb8306844bccec7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B1D05F1A08F2D472.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b1d05f1a08f2d472(regime);
                    bencher.iter(|| rust_b1d05f1a08f2d472(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B1D05F1A08F2D472.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b1d05f1a08f2d472(regime);
                    bencher.iter(|| reference_b1d05f1a08f2d472(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EE6006215B089E07.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ee6006215b089e07(regime);
                    bencher.iter(|| native_ee6006215b089e07(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EE6006215B089E07.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ee6006215b089e07(regime);
                    bencher.iter(|| rust_ee6006215b089e07(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EE6006215B089E07.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ee6006215b089e07(regime);
                    bencher.iter(|| reference_ee6006215b089e07(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_482928F3DABC4B5E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_482928f3dabc4b5e(regime);
                    bencher.iter(|| native_482928f3dabc4b5e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_482928F3DABC4B5E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_482928f3dabc4b5e(regime);
                    bencher.iter(|| rust_482928f3dabc4b5e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_482928F3DABC4B5E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_482928f3dabc4b5e(regime);
                    bencher.iter(|| reference_482928f3dabc4b5e(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_33174ADAFADAFD10 , RUST_33174ADAFADAFD10 , REFERENCE_33174ADAFADAFD10 , NATIVE_64615ACAF295BAE9 , RUST_64615ACAF295BAE9 , REFERENCE_64615ACAF295BAE9 , RUST_9E81FC410F1D9855 , REFERENCE_9E81FC410F1D9855 , RUST_36B9196C3239B22E , REFERENCE_36B9196C3239B22E , NATIVE_BD942F87320537D0 , RUST_BD942F87320537D0 , REFERENCE_BD942F87320537D0 , RUST_96C99CFD5EA4E930 , REFERENCE_96C99CFD5EA4E930 , NATIVE_B0AD045BF3FFE0F8 , RUST_B0AD045BF3FFE0F8 , REFERENCE_B0AD045BF3FFE0F8 , RUST_382E38BFFCDA587E , REFERENCE_382E38BFFCDA587E , NATIVE_B02EA4066AB1A69B , RUST_B02EA4066AB1A69B , REFERENCE_B02EA4066AB1A69B , NATIVE_7A93A9CD2954E8A0 , RUST_7A93A9CD2954E8A0 , REFERENCE_7A93A9CD2954E8A0 , NATIVE_54DBB6CE9A1DCCDA , RUST_54DBB6CE9A1DCCDA , REFERENCE_54DBB6CE9A1DCCDA , NATIVE_820492E620E7CB28 , RUST_820492E620E7CB28 , REFERENCE_820492E620E7CB28 , RUST_F9E35F5D733169D9 , REFERENCE_F9E35F5D733169D9 , RUST_9C203D2A018DA54F , REFERENCE_9C203D2A018DA54F , RUST_F7714F7D1AC42061 , REFERENCE_F7714F7D1AC42061 , NATIVE_AD0F67A078161B20 , RUST_AD0F67A078161B20 , REFERENCE_AD0F67A078161B20 , RUST_154D3884A831DB5C , REFERENCE_154D3884A831DB5C , RUST_164DB854AE3EC179 , REFERENCE_164DB854AE3EC179 , RUST_200F60A536A68543 , REFERENCE_200F60A536A68543 , RUST_249B14E8D424911B , REFERENCE_249B14E8D424911B , NATIVE_4793EDEA741DB311 , RUST_4793EDEA741DB311 , REFERENCE_4793EDEA741DB311 , RUST_508E699876971792 , REFERENCE_508E699876971792 , RUST_6E08172E0432ADA8 , REFERENCE_6E08172E0432ADA8 , NATIVE_87943DC093A5F2C7 , RUST_87943DC093A5F2C7 , REFERENCE_87943DC093A5F2C7 , RUST_9A80A07874F251C8 , REFERENCE_9A80A07874F251C8 , RUST_AFB8306844BCCEC7 , REFERENCE_AFB8306844BCCEC7 , RUST_B1D05F1A08F2D472 , REFERENCE_B1D05F1A08F2D472 , NATIVE_EE6006215B089E07 , RUST_EE6006215B089E07 , REFERENCE_EE6006215B089E07 , NATIVE_482928F3DABC4B5E , RUST_482928F3DABC4B5E , REFERENCE_482928F3DABC4B5E] , } , } ,);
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
